//! Check on the main queue, fetch off it. Only an explicit install event may restart PP.
mod download;
mod install;
mod notes;
mod release;
mod schedule;

use crate::platform::{call, enabled, later, on_main, read, t};
use download::Archive;
use release::Release;
use serde_json::json;
use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

const MODEL: &str = "Contents/Resources/Engine/model.gguf";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const FREQUENCY: &str = "updateFrequency";
const AUTO: &str = "autoDownloadUpdates";
const LAST: &str = "lastUpdateCheck";
const DEFERRED: &str = "deferredDownload";
const CHECK_FAILED: &str = "Could not check for updates. Try again later.";

enum State {
    Idle,
    Checking(Option<Release>),
    Current,
    Failed(&'static str),
    Available(Release, Option<&'static str>),
    Fetching {
        release: Release,
        cancel: Arc<AtomicBool>,
        percent: u8,
    },
    Ready(Release, Archive),
    Installing,
}

impl State {
    fn release(&self) -> Option<&Release> {
        match self {
            Self::Checking(Some(r))
            | Self::Available(r, _)
            | Self::Fetching { release: r, .. }
            | Self::Ready(r, _) => Some(r),
            _ => None,
        }
    }

    fn status(&self) -> String {
        match self {
            Self::Idle => t("No checks yet"),
            Self::Checking(_) => t("Checking for Updates…"),
            Self::Current => call("t", "PP %@ Is Up to Date", VERSION),
            Self::Failed(key) | Self::Available(_, Some(key)) => t(key),
            Self::Available(r, None) => call(
                "t",
                "PP %@ is available",
                &if r.size < 1_000_000_000 {
                    format!("{} · {:.1} MB", r.version, r.size as f64 / 1e6)
                } else {
                    format!("{} · {:.2} GB", r.version, r.size as f64 / 1e9)
                },
            ),
            Self::Fetching { percent: 100, .. } => t("Verifying Download…"),
            Self::Fetching { percent, .. } => call("t", "Downloading · %@", &format!("{percent}%")),
            Self::Ready(r, _) => call("t", "PP %@ is ready to install", &r.version),
            Self::Installing => t("Installing Update…"),
        }
    }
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
pub fn has_update() -> bool {
    STATE.with_borrow(|s| s.release().is_some())
}

fn frequency() -> String {
    match read(FREQUENCY).as_str() {
        value @ ("manual" | "hourly" | "weekly") => value.into(),
        _ => "daily".into(),
    }
}

pub fn settings() -> (String, bool) {
    (frequency(), enabled(AUTO))
}

fn render(mode: &str) {
    let data = STATE.with_borrow(|s| {
        let release = s.release();
        let phase = match s {
            State::Idle => "unchecked",
            State::Checking(_) => "checking",
            State::Fetching { .. } => "fetching",
            State::Ready(..) => "ready",
            State::Available(..) => "available",
            State::Installing => "installing",
            _ => "idle",
        };
        json!({
            "version": VERSION, "phase": phase, "status": s.status(),
            "notesVersion": release.map_or(VERSION, |r| &r.version),
            "notes": notes::localized(release.map(|r| r.notes.as_str()).unwrap_or_else(|| notes::bundled()), &call("locale", "", "")),
            "last": read(LAST).parse::<u64>().unwrap_or_default(),
            "canInstall": crate::app::can_install(),
            "percent": if let State::Fetching{percent,..}=s { *percent } else {0},
            "error": matches!(s, State::Failed(_) | State::Available(_, Some(_))),
        })
    });
    call("updates", &data.to_string(), mode);
}

fn set(state: State) {
    STATE.set(state);
    render("");
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn check_if_due() {
    let last = read(LAST).parse().unwrap_or_default();
    let (choice, _) = settings();
    if schedule::due(&choice, last, now()) {
        check();
    }
}

fn tick() {
    check_if_due();
    // Re-evaluate wall time after sleep and preference changes.
    later(300_000, tick);
}

fn check() {
    let previous = match STATE.replace(State::Idle) {
        State::Available(r, _) => Some(r),
        State::Idle | State::Current | State::Failed(_) => None,
        state => {
            STATE.set(state);
            return;
        }
    };
    call("write", LAST, &now().to_string());
    set(State::Checking(previous));
    thread::spawn(|| {
        let result = download::latest();
        on_main(move || match result {
            Ok(Some(r)) => {
                set(State::Available(r, None));
                auto_download();
            }
            Ok(None) => set(State::Current),
            Err(()) => {
                if let State::Checking(Some(r)) = STATE.replace(State::Failed(CHECK_FAILED)) {
                    STATE.set(State::Available(r, Some(CHECK_FAILED)));
                }
                render("");
            }
        });
    });
}

fn auto_download() {
    let automatic = enabled(AUTO);
    let deferred = read(DEFERRED);
    if STATE.with_borrow(|s| {
        matches!(s, State::Available(r, _) if schedule::auto_download(automatic, &deferred, &r.version))
    }) {
        start_download();
    }
}

pub fn handle(action: &str) {
    match action {
        "update.launch" => tick(),
        "update.about" => render("show"),
        "update.refresh" => render(""),
        "update.check" => check(),
        "update.automatic" => {
            let automatic = !enabled(AUTO);
            call("write", AUTO, if automatic { "1" } else { "0" });
            if automatic {
                call("write", DEFERRED, "");
                auto_download();
            }
            render("");
        }
        "update.download" => start_download(),
        "update.cancel" => cancel(),
        "update.discard" if STATE.with_borrow(|s| matches!(s, State::Ready(..))) => {
            if let State::Ready(r, _) = STATE.replace(State::Idle) {
                call("write", DEFERRED, &r.version);
                set(State::Available(r, None));
            }
        }
        "update.install" if crate::app::can_install() => start_install(),
        _ => {
            if let Some(value @ ("manual" | "hourly" | "daily" | "weekly")) =
                action.strip_prefix("update.frequency:")
            {
                call("write", FREQUENCY, value);
                render("");
                check_if_due();
            }
        }
    }
}

pub fn shutdown() {
    cancel();
    STATE.set(State::Idle);
}

pub fn cancel() {
    STATE.with_borrow(|state| {
        if let State::Fetching {
            cancel, release, ..
        } = state
        {
            call("write", DEFERRED, &release.version);
            cancel.store(true, Ordering::Release)
        }
    });
}

fn start_download() {
    let Some(release) = STATE.with_borrow(|s| match s {
        State::Available(r, _) => Some(r.clone()),
        _ => None,
    }) else {
        return;
    };
    let cancel = Arc::new(AtomicBool::new(false));
    set(State::Fetching {
        release: release.clone(),
        cancel: cancel.clone(),
        percent: 0,
    });
    thread::spawn(move || {
        let mut last = 0;
        let result = install::target()
            .map_err(|error| error.message())
            .and_then(|_| {
                download::fetch(&release, |value| {
                    if value != last {
                        last = value;
                        on_main(move || {
                            STATE.with_borrow_mut(|s| {
                                if let State::Fetching { percent, .. } = s {
                                    *percent = value;
                                }
                            });
                            render("");
                        });
                    }
                    !cancel.load(Ordering::Acquire)
                })
                .map_err(|_| "Download failed or could not be verified.")
            });
        on_main(move || {
            if cancel.load(Ordering::Acquire) {
                drop(result);
                set(State::Available(release, None));
            } else {
                match result {
                    Ok(file) => {
                        STATE.set(State::Ready(release, file));
                        render("show");
                    }
                    Err(message) => set(State::Available(release, Some(message))),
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
    render("");
    thread::spawn(move || {
        let result = install::install(archive.path(), &release.version, release.reuse_model);
        drop(archive);
        on_main(move || match result {
            Ok(()) => {
                call("exit", "", "");
            }
            Err(error) => {
                set(State::Failed(error.message()));
                crate::app::connect();
            }
        });
    });
}
