//! Main-thread controller. Only owned text and a request ID cross the worker boundary.
use crate::{
    access::{self, Target},
    engine, lifecycle, menu,
    platform::{call, enabled, on_main, t},
    translate, update, voice,
};
use std::cell::RefCell;

struct Dictation {
    target: Target,
    locale: String,
    destination: Option<(&'static str, &'static str)>,
}
#[derive(Default)]
struct State {
    quit_after_download: bool,
    request: u64,
    dictation: Option<Dictation>,
    message: Option<String>,
    unsent: Option<String>,
}
thread_local! {static STATE:RefCell<State>=RefCell::default();}

fn busy() -> bool {
    STATE.with_borrow(|s| s.dictation.is_some())
}
pub fn prepare_install() {
    close();
    access::uninstall();
}
pub fn download_finished() {
    if STATE.with_borrow(|s| s.quit_after_download) {
        call("exit", "", "");
    }
}

pub(crate) fn connect() -> bool {
    if update::installing() {
        return false;
    }
    let installed = access::install(toggle, search);
    if busy() {
        access::set_lookup_enabled(false)
    }
    installed
}
fn status(text: &str, symbol: &str) {
    STATE.with_borrow_mut(|s| s.message = (!text.is_empty()).then(|| text.to_owned()));
    call("status", text, symbol);
}
fn report(text: String) {
    call("toast", &text, "");
    STATE.with_borrow_mut(|s| s.message = Some(text));
}
fn finish(result: Result<(), String>) {
    match result {
        Ok(()) => status("", ""),
        Err(key) => report(t(&key)),
    }
}
fn restore() {
    if lifecycle::mapping_enabled() {
        finish(lifecycle::set_mapping(false))
    }
}

pub fn handle(command: &str) {
    if update::installing() && !matches!(command, "menu" | "quit") {
        return;
    }
    match command {
        "update.install" if busy() || STATE.with_borrow(|s| s.unsent.is_some()) => {}
        command if command.starts_with("update.") => update::handle(command),
        "launch" => {
            restore();
            connect();
        }
        "menu" => {
            let installed = connect();
            let (message, unsent) = STATE.with_borrow(|s| (s.message.clone(), s.unsent.is_some()));
            menu::render(message, busy(), unsent, installed);
        }
        "close" => close(),
        "clipboard" if !busy() => {
            let text = call("paste", "", "");
            if text.trim().is_empty() {
                report(t("Copy text before translating."))
            } else {
                search(text)
            }
        }
        "copy" | "discard" => {
            if let Some(text) = STATE.with_borrow_mut(|s| s.unsent.take())
                && command == "copy"
            {
                call("copy", &text, "");
            }
            if !busy() {
                status("", "")
            }
        }
        "connect" => {
            connect();
        }
        "access" => crate::permissions::accessibility(),
        "authorize" => crate::permissions::audio(finish),
        "map" => {
            if call(
                "confirm",
                &t("Use the microphone key for dictation?"),
                &t("PP will map the microphone key on this keyboard to F5 until you quit."),
            ) == "1"
            {
                finish(lifecycle::set_mapping(true))
            }
        }
        "restore" => restore(),
        "context" => {
            call(
                "write",
                "independentChunks",
                if enabled("independentChunks") {
                    "0"
                } else {
                    "1"
                },
            );
        }
        "login" if !busy() => {
            finish(lifecycle::set_login(lifecycle::login_status() == 0));
            if lifecycle::login_status() == 2 {
                status(&t("Allow PP in Login Items"), "")
            }
        }
        "settings" => lifecycle::open_login_settings(),
        "remove" if !busy() && !update::downloading() => {
            close();
            access::uninstall();
            match lifecycle::uninstall() {
                Ok(()) => {
                    call("exit", "", "");
                }
                Err(key) => {
                    connect();
                    report(t(&key))
                }
            }
        }
        "exit" if update::downloading() => {
            STATE.with_borrow_mut(|s| s.quit_after_download = true);
            update::cancel();
        }
        "exit" => {
            call("exit", "", "");
        }
        "quit" => {
            update::shutdown();
            close();
            access::uninstall();
            restore();
        }
        _ => {
            if let Some((key @ ("interfaceLanguage" | "voice" | "target" | "translated"), value)) =
                command.split_once(':')
            {
                call("write", key, value);
                if key == "interfaceLanguage" && !busy() {
                    status("", "")
                }
            }
        }
    }
}

fn close() {
    let recording = STATE.with_borrow_mut(|s| {
        s.request = translate::next();
        s.dictation.take().is_some()
    });
    if recording {
        voice::cancel();
        access::set_lookup_enabled(true)
    }
    call("hide", "", "");
    status("", "");
}

fn show(title: String, original: &str, body: &str, note: &str) {
    let data = serde_json::json!({"title":title,"original":original,"body":body,"note":note});
    call("show", &data.to_string(), "");
}

fn translate_text(
    text: String,
    lang: &'static str,
    done: impl FnOnce(String, Option<String>) + Send + 'static,
) {
    let id = STATE.with_borrow(|s| s.request);
    let context = !enabled("independentChunks");
    std::thread::spawn(move || {
        let result = translate::run(id, &engine(), &text, lang, context);
        on_main(move || {
            if STATE.with_borrow(|s| s.request == id) {
                done(text, result)
            }
        });
    });
}

fn search(text: String) {
    if busy() {
        return;
    }
    close();
    let target = menu::target();
    let definition = if text.encode_utf16().take(65).count() < 65 {
        call("dictionary", &text, "")
    } else {
        String::new()
    };
    show(
        call("t", "Translating to %@…", &menu::label(target)),
        &text,
        &definition,
        "",
    );
    translate_text(text, target.1, move |text, result| {
        if let Some(output) = result {
            show(t("Translation"), &text, &output, &definition)
        } else {
            if definition.is_empty() {
                close()
            } else {
                show(t("Dictionary"), &text, &definition, "")
            }
            report(t("Local translation failed. Try a shorter selection."));
        }
    });
}

fn toggle() {
    if busy() {
        voice::stop();
        return;
    }
    close();
    if !voice::authorized() {
        return report(t(
            "Allow microphone and speech recognition from the PP menu.",
        ));
    }
    let Some(target) = Target::capture() else {
        return report(t("Click in an editable text field first."));
    };
    let locale = menu::locale();
    let destination = enabled("translated").then(menu::target);
    STATE.with_borrow_mut(|s| {
        s.dictation = Some(Dictation {
            target,
            locale: locale.clone(),
            destination,
        })
    });
    access::set_lookup_enabled(false);
    status(&t("Preparing to dictate…"), "mic");
    voice::start(
        &locale,
        || status(&t("Listening · Press F5 to stop"), "waveform"),
        recognized,
    );
}

fn recognized(result: Result<String, String>) {
    let Some((destination, locale)) = STATE.with_borrow(|s| {
        s.dictation
            .as_ref()
            .map(|d| (d.destination, d.locale.clone()))
    }) else {
        return;
    };
    match (result, destination) {
        (Err(key), _) => {
            close();
            report(call("t", &key, &locale))
        }
        (Ok(text), None) => insert(text),
        (Ok(text), Some(lang)) => {
            status(
                &call("t", "Translating to %@…", &menu::label(lang)),
                "character.bubble",
            );
            translate_text(text, lang.1, |original, result| match result {
                Some(output) => insert(output),
                None => recover(
                    original,
                    "Translation failed. Copy the original from the PP menu.",
                ),
            })
        }
    }
}
fn recover(text: String, key: &str) {
    close();
    STATE.with_borrow_mut(|s| s.unsent = Some(text));
    report(t(key));
}
fn insert(text: String) {
    let Some(session) = STATE.with_borrow_mut(|s| s.dictation.take()) else {
        return;
    };
    access::set_lookup_enabled(true);
    if session.target.insert(&text) {
        close()
    } else {
        recover(text, "Text wasn’t inserted. Copy it from the PP menu.")
    }
}
