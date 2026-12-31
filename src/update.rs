//! Explicit updates only. The application never schedules a background check.
mod download;
mod install;
mod release;

use crate::platform::{call, on_main, t};
use download::Archive;
use release::Release;
use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
enum State {
    Idle,
    Checking,
    Current,
    Available(Release),
    Fetching {
        cancel: Arc<AtomicBool>,
        percent: u8,
    },
    Ready(Release, Archive),
    Installing,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State::Idle) };
}

pub fn installing() -> bool {
    STATE.with_borrow(|s| matches!(s, State::Installing))
}
pub fn downloading() -> bool {
    STATE.with_borrow(|s| matches!(s, State::Fetching { .. }))
}

fn title(state: &State) -> String {
    match state {
        State::Idle => t("Check for Updates…"),
        State::Checking => t("Checking for Updates…"),
        State::Current => call("t", "PP %@ Is Up to Date", VERSION),
        State::Available(r) => call(
            "t",
            "Download PP %@",
            &format!("{} · {:.2} GB", r.version, r.size as f64 / 1e9),
        ),
        State::Fetching { percent: 100, .. } => t("Verifying Download…"),
        State::Fetching { percent, .. } => call("t", "Downloading · %@", &format!("{percent}%")),
        State::Ready(r, _) => call("t", "Install %@ and Restart", &r.version),
        State::Installing => t("Installing Update…"),
    }
}

pub fn actions(can_install: bool) -> Vec<(String, &'static str, bool)> {
    STATE.with_borrow(|s| {
        let mut actions = vec![];
        match s {
            State::Idle => actions.push((title(s), "update.check", true)),
            State::Checking | State::Installing => actions.push((title(s), "", false)),
            State::Current => {
                actions.push((title(s), "", false));
                actions.push((t("Check for Updates…"), "update.check", true))
            }
            State::Available(_) | State::Ready(..) => {
                if matches!(s, State::Available(_)) {
                    actions.push((title(s), "update.download", true))
                } else {
                    actions.push((title(s), "update.install", can_install))
                }
                actions.push((t("Release Notes…"), "update.notes", true));
                if matches!(s, State::Ready(..)) {
                    actions.push((t("Discard Download"), "update.discard", true))
                } else {
                    actions.push((t("Check for Updates…"), "update.check", true))
                }
            }
            State::Fetching { .. } => {
                actions.push((title(s), "update.progress", false));
                actions.push((t("Cancel Download"), "update.cancel", true));
            }
        }
        actions
    })
}

fn announce(state: State) {
    let text = title(&state);
    STATE.set(state);
    call("notice", &text, "");
}
fn fail(key: &str) {
    STATE.set(State::Idle);
    call("toast", &t(key), "");
}

pub fn handle(action: &str) {
    match action {
        "update.check"
            if STATE.with_borrow(|s| {
                matches!(s, State::Idle | State::Current | State::Available(_))
            }) =>
        {
            STATE.set(State::Checking);
            thread::spawn(|| {
                let result = download::latest();
                on_main(move || match result {
                    Ok(Some(r)) => announce(State::Available(r)),
                    Ok(None) => announce(State::Current),
                    Err(()) => fail("Could not check for updates. Try again later."),
                });
            });
        }
        "update.notes" => {
            let version = STATE.with_borrow(|s| match s {
                State::Available(r) | State::Ready(r, _) => Some(r.version.clone()),
                _ => None,
            });
            if let Some(version) = version {
                call("notes", &version, "");
            }
        }
        "update.download" => start_download(),
        "update.cancel" => cancel(),
        "update.discard" if STATE.with_borrow(|s| matches!(s, State::Ready(..))) => {
            STATE.set(State::Idle)
        }
        "update.install" => start_install(),
        _ => {}
    }
}

pub fn shutdown() {
    cancel();
    STATE.set(State::Idle);
}

pub fn cancel() {
    STATE.with_borrow(|state| {
        if let State::Fetching { cancel, .. } = state {
            cancel.store(true, Ordering::Release)
        }
    });
}

fn start_download() {
    let Some(release) = STATE.with_borrow(|s| match s {
        State::Available(r) => Some(r.clone()),
        _ => None,
    }) else {
        return;
    };
    let cancel = Arc::new(AtomicBool::new(false));
    STATE.set(State::Fetching {
        cancel: cancel.clone(),
        percent: 0,
    });
    thread::spawn(move || {
        let mut last = 0;
        let result = download::fetch(&release, |value| {
            if value != last {
                last = value;
                on_main(move || {
                    let text = STATE.with_borrow_mut(|s| {
                        if let State::Fetching { percent, .. } = s {
                            *percent = value;
                            return Some(title(s));
                        }
                        None
                    });
                    if let Some(text) = text {
                        call("progress", &text, "");
                    }
                });
            }
            !cancel.load(Ordering::Acquire)
        });
        on_main(move || {
            if cancel.load(Ordering::Acquire) {
                drop(result);
                STATE.set(State::Available(release));
            } else {
                match result {
                    Ok(file) => announce(State::Ready(release, file)),
                    Err(()) => fail("Download failed or could not be verified."),
                }
            }
            crate::app::download_finished();
        });
    });
}

fn start_install() {
    if !STATE.with_borrow(|s| matches!(s, State::Ready(..))) {
        return;
    }
    let State::Ready(release, archive) = STATE.replace(State::Installing) else {
        return;
    };
    crate::app::prepare_install();
    call("notice", &t("Installing Update…"), "");
    thread::spawn(move || {
        let result = std::env::current_exe().ok().and_then(|exe| {
            let app = exe.ancestors().nth(3)?;
            install::install(app, archive.path(), &release.version).ok()
        });
        drop(archive);
        on_main(move || {
            if result.is_some() {
                call("exit", "", "");
            } else {
                fail("Could not install the update. Quit PP and update manually.");
                crate::app::connect();
            }
        });
    });
}
