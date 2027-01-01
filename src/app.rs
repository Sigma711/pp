//! Main-thread controller. Only owned text and a request ID cross the worker boundary.
mod cards;
mod dictation;
use crate::{
    access::{self, Capture, Target},
    engine, lifecycle, menu,
    platform::{call, enabled, on_main, t},
    translate, update, voice,
};
use std::cell::RefCell;

struct Dictation {
    live: dictation::Live,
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
        command if command.starts_with("dictionary.") => update::dictionaries::handle(command),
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
        "dictation.finish" => voice::stop(),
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
        call("hideDictation", "", "");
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
    preview: bool,
    text: String,
    lang: &'static str,
    done: impl FnOnce(String, Option<String>) + Send + 'static,
) {
    let id = STATE.with_borrow(|s| s.request);
    let context = !enabled("independentChunks");
    std::thread::spawn(move || {
        let run = if preview {
            translate::preview
        } else {
            translate::run
        };
        let result = run(id, &engine(), &text, lang, context);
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
    let sample: String = text.chars().take(1024).collect();
    let source = call("detect", &sample, "");
    let target = crate::routes::destination(&source);
    let context = !enabled("independentChunks");
    let id = STATE.with_borrow_mut(|s| s.cards.push(text.clone(), target.1, context, source));
    show(id, menu::label(target), &text, "", "", true);
    start_card();
}

fn start_card() {
    let Some((mut job, cancelled)) = STATE.with_borrow_mut(|s| s.cards.start()) else {
        return;
    };
    std::thread::spawn(move || {
        let root = engine();
        let stale = || cancelled.load(std::sync::atomic::Ordering::Relaxed);
        let id = job.id;
        if let Some(mut notes) = job.notes.take() {
            let (batch, offset) = notes.next_batch();
            let section =
                translate::gloss::localize_from(&root, &batch, job.language, offset, stale);
            on_main(move || {
                if STATE.with_borrow_mut(|s| s.cards.complete(id)) {
                    if let Some(section) = section {
                        notes.append(&section);
                        show(
                            id,
                            t(if notes.output.is_some() {
                                "Translation"
                            } else {
                                "Dictionary"
                            }),
                            &job.text,
                            notes.output.as_deref().unwrap_or_default(),
                            &notes.translated,
                            false,
                        );
                        if notes.has_more() {
                            STATE.with_borrow_mut(|s| s.cards.notes(job, notes));
                        }
                    } else if notes.output.is_none() && notes.translated.is_empty() {
                        call("dismissCard", &id.to_string(), "");
                    }
                }
                start_card();
            });
            return;
        }

        let definition = translate::gloss::for_source(&root, &job.text, &job.source);
        if job.language == "English"
            && let Some(entry) = definition.clone()
        {
            let original = job.text.clone();
            on_main(move || {
                if STATE.with_borrow(|s| s.cards.accepts(id)) {
                    show(id, t("Translation"), &original, "", &entry, true);
                }
            });
        }
        let result = translate::run_until(&root, &job.text, job.language, job.context, stale);
        on_main(move || {
            if STATE.with_borrow_mut(|s| s.cards.complete(id)) {
                let direct = definition
                    .as_deref()
                    .filter(|_| job.language == "English")
                    .unwrap_or_default();
                if let Some(output) = &result {
                    show(id, t("Translation"), &job.text, output, direct, false);
                } else {
                    if !direct.is_empty() {
                        show(id, t("Dictionary"), &job.text, "", direct, false);
                    } else if definition.is_none() {
                        call("dismissCard", &id.to_string(), "");
                    }
                    report(t("Local translation failed. Try a shorter selection."));
                }
                if job.language != "English"
                    && let Some(entry) = definition
                {
                    STATE.with_borrow_mut(|s| s.cards.notes(job, cards::Notes::new(entry, result)));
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
            live: dictation::Live::new(destination.is_some()),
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
        || {
            status(&t("Listening · Press F5 to stop"), "recording");
            render_dictation();
        },
        partial,
        recognized,
    );
}

fn render_dictation() {
    let data = STATE.with_borrow(|state| {
        let live = &state.dictation.as_ref()?.live;
        Some(serde_json::json!({
            "source": live.source(),
            "translation": live.translation(),
            "finishing": live.finishing()
        }))
    });
    if let Some(data) = data {
        call("dictation", &data.to_string(), "");
    }
}

// Manual stops and the recording deadline share the same UI transition.
pub(crate) fn dictation_finishing() {
    if STATE.with_borrow_mut(|s| s.dictation.as_mut().is_some_and(|d| d.live.finish())) {
        status(&t("Finishing dictation…"), "finishing");
        render_dictation();
    }
}

fn partial(text: String) {
    let changed = STATE.with_borrow_mut(|s| {
        let Some(d) = &mut s.dictation else {
            return false;
        };
        if d.live.finishing() || d.live.source() == text {
            return false;
        }
        d.live.revise(text);
        true
    });
    if changed {
        render_dictation();
        schedule_preview();
    }
}

fn schedule_preview() {
    let token = STATE.with_borrow_mut(|state| {
        state
            .dictation
            .as_mut()?
            .live
            .schedule()
            .then_some(state.request)
    });
    let Some(token) = token else { return };
    crate::platform::later(350, move || {
        let work = STATE.with_borrow_mut(|s| {
            if s.request != token {
                return None;
            }
            let d = s.dictation.as_mut()?;
            Some((d.live.begin_preview()?, d.destination?.1))
        });
        if let Some((text, language)) = work {
            translate_text(true, text, language, |input, result| {
                let changed = STATE.with_borrow_mut(|s| {
                    s.dictation
                        .as_mut()
                        .is_some_and(|d| d.live.receive(input, result))
                });
                render_dictation();
                if changed {
                    schedule_preview();
                }
            });
        }
    });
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
            // Final text wins even when a preview is waiting for the engine.
            let ready = STATE.with_borrow_mut(|s| {
                s.request = translate::next();
                let live = &mut s.dictation.as_mut()?.live;
                live.finish();
                live.revise(text.clone());
                live.exact_translation().map(str::to_owned)
            });
            if let Some(output) = ready {
                return insert(output);
            }
            render_dictation();
            status(
                &call("t", "Translating to %@…", &menu::label(lang)),
                "character.bubble",
            );
            translate_text(false, text, lang.1, |original, result| match result {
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
    let Some(target) = STATE.with_borrow_mut(|s| s.dictation.as_mut().map(|d| d.target.take()))
    else {
        return;
    };
    if target.is_some_and(|target| target.insert(&text)) {
        close()
    } else {
        recover(text, "Text wasn’t inserted. Copy it from the PP menu.")
    }
}
