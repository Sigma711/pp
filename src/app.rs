//! Main-thread controller. Only owned text and a request ID cross the worker boundary.
mod cards;
use crate::{
    access::{self, Capture, Target},
    engine, lifecycle, menu,
    platform::{call, enabled, on_main, t},
    translate, update, voice,
};
use std::cell::RefCell;

struct Dictation {
    target: Option<Target>,
    locale: String,
    destination: Option<(&'static str, &'static str)>,
}
#[derive(Default)]
struct State {
    quit_after_download: bool,
    request: u64,
    cards: cards::Queue,
    dictation: Option<Dictation>,
    unsent: Option<String>,
}
thread_local! {static STATE:RefCell<State>=RefCell::default();}

fn busy() -> bool {
    STATE.with_borrow(|s| s.dictation.is_some())
}
pub fn can_install() -> bool {
    !busy() && STATE.with_borrow(|s| s.unsent.is_none())
}

fn close_cards() {
    STATE.with_borrow_mut(|s| s.cards.clear());
    call("hide", "", "");
}

pub fn prepare_install() {
    close_cards();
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
    call("status", text, symbol);
}
fn report(text: String) {
    call("toast", &text, "");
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
        command if command.starts_with("update.") => update::handle(command),
        "launch" => {
            restore();
            connect();
            update::handle("update.launch");
        }
        "menu" => {
            connect();
            let unsent = STATE.with_borrow(|s| s.unsent.is_some());
            menu::render(busy(), unsent);
        }
        "close" => close(),
        "closeAll" => close_cards(),
        "preferences" => menu::show_preferences(busy(), connect(), "show"),
        "preferences.refresh" => menu::show_preferences(busy(), connect(), ""),
        _ if !busy() && command.starts_with("shortcut.clear:") => {
            call("clearShortcut", &command["shortcut.clear:".len()..], "");
        }
        _ if command.starts_with("route:") => crate::routes::edit(&command[6..]),
        _ if !busy() && command.starts_with("shortcut:") => {
            call("shortcut", &command["shortcut:".len()..], "");
        }
        "selection" if !busy() => {
            if !access::trusted() {
                crate::permissions::accessibility();
            } else if let Some(text) = access::selected_text() {
                search(text)
            } else {
                report(t("No readable selection. Select text and try again."));
            }
        }
        _ if command.starts_with("service:") => {
            let text = &command["service:".len()..];
            if busy() {
                report(t("Finish dictation before translating."));
            } else if !text.trim().is_empty() {
                search(text.to_owned());
            }
        }
        _ if command.starts_with("dismiss:") => {
            if let Ok(id) = command["dismiss:".len()..].parse() {
                STATE.with_borrow_mut(|s| s.cards.dismiss(id));
            }
        }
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
            update::handle("update.refresh");
            if !busy() {
                status("", "")
            }
        }
        "connect" => {
            connect();
        }
        "access" => crate::permissions::accessibility(),
        "authorize" => crate::permissions::audio(|result| {
            finish(result);
            menu::show_preferences(busy(), connect(), "");
        }),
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
            if lifecycle::login_status() == 2 {
                lifecycle::open_login_settings();
                return;
            }
            finish(lifecycle::set_login(lifecycle::login_status() == 0));
            if lifecycle::login_status() == 2 {
                status(&t("Allow PP in Login Items"), "")
            }
        }
        "settings" => lifecycle::open_login_settings(),
        "remove" if !busy() && !update::downloading() => {
            close_cards();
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
            close_cards();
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
                if key == "interfaceLanguage" {
                    update::handle("update.refresh");
                }
                if matches!(key, "interfaceLanguage" | "translated") && !busy() {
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
    status("", "");
    update::handle("update.refresh");
}

fn show(id: u64, title: String, original: &str, body: &str, note: &str, loading: bool) {
    let data = serde_json::json!({"id":id,"loading":loading,"title":title,"original":original,"body":body,"note":note});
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
    let target = crate::routes::fixed().unwrap_or_else(|| {
        let sample: String = text.chars().take(1024).collect();
        crate::routes::destination(&call("detect", &sample, ""))
    });
    let definition = if text.encode_utf16().take(65).count() < 65 {
        call("dictionary", &text, "")
    } else {
        String::new()
    };
    let context = !enabled("independentChunks");
    let id = STATE.with_borrow_mut(|s| {
        s.cards
            .push(text.clone(), target.1, context, definition.clone())
    });
    show(id, menu::label(target), &text, "", &definition, true);
    start_card();
}

fn start_card() {
    let Some((job, cancelled)) = STATE.with_borrow_mut(|s| s.cards.start()) else {
        return;
    };
    std::thread::spawn(move || {
        let result = translate::run_until(&engine(), &job.text, job.language, job.context, || {
            cancelled.load(std::sync::atomic::Ordering::Relaxed)
        });
        on_main(move || {
            if STATE.with_borrow_mut(|s| s.cards.complete(job.id)) {
                match result {
                    Some(output) => show(
                        job.id,
                        t("Translation"),
                        &job.text,
                        &output,
                        &job.definition,
                        false,
                    ),
                    None => {
                        if job.definition.is_empty() {
                            call("dismissCard", &job.id.to_string(), "");
                        } else {
                            show(
                                job.id,
                                t("Dictionary"),
                                &job.text,
                                "",
                                &job.definition,
                                false,
                            );
                        }
                        report(t("Local translation failed. Try a shorter selection."));
                    }
                }
            }
            start_card();
        });
    });
}

fn toggle() {
    if call("recordingShortcut", "", "") == "1" {
        return;
    }
    if busy() {
        voice::stop();
        return;
    }
    close();
    if !voice::authorized() {
        return report(t("Allow microphone and speech recognition in PP Settings."));
    }
    match Target::capture() {
        Capture::Pending(pid) => {
            // WebKit may create its accessibility tree on the first query.
            // Retry once without blocking the main queue or following focus.
            let token = STATE.with_borrow(|s| s.request);
            crate::platform::later(85, move || {
                if STATE.with_borrow(|s| s.request == token) && !busy() {
                    begin_dictation(Target::capture_for(pid));
                }
            });
        }
        capture => begin_dictation(capture),
    }
}

fn begin_dictation(capture: Capture) {
    let target = match capture {
        Capture::Target(target) => Some(target),
        // An opaque editor can still use dictation. Never redirect its result
        // to a field discovered later, or replace the clipboard automatically.
        Capture::Unavailable => None,
        Capture::Blocked | Capture::Pending(_) => {
            return report(t(
                "Dictation is unavailable here. Try an unprotected text field.",
            ));
        }
    };
    let locale = menu::locale();
    let destination = enabled("translated").then(|| crate::routes::destination(&locale));
    STATE.with_borrow_mut(|s| {
        s.dictation = Some(Dictation {
            target,
            locale: locale.clone(),
            destination,
        })
    });
    update::handle("update.refresh");
    access::set_lookup_enabled(false);
    status(&t("Preparing to dictate…"), "mic");
    voice::start(
        &locale,
        || {
            STATE.with_borrow(|s| {
                s.dictation.as_ref().is_some_and(|d| match &d.target {
                    Some(target) => target.still_focused(),
                    None => matches!(Target::capture(), Capture::Unavailable),
                })
            })
        },
        || status(&t("Listening · Press F5 to stop"), "recording"),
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
    update::handle("update.refresh");
    report(t(key));
}
fn insert(text: String) {
    let Some(session) = STATE.with_borrow_mut(|s| s.dictation.take()) else {
        return;
    };
    access::set_lookup_enabled(true);
    if session.target.is_some_and(|target| target.insert(&text)) {
        close()
    } else {
        recover(text, "Text wasn’t inserted. Copy it from the PP menu.")
    }
}
