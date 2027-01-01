use super::{model, render};
use crate::platform::{call, on_main, t};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

enum State {
    Idle,
    Checking,
    Available(model::Offer),
    Fetching {
        offer: model::Offer,
        cancel: Arc<AtomicBool>,
        percent: u8,
    },
    Current,
    Failed(Option<model::Offer>),
    Installed,
}

impl State {
    fn phase(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Checking => "checking",
            Self::Available(_) => "available",
            Self::Fetching {
                cancel, percent, ..
            } if *percent == 100 || cancel.load(Ordering::Acquire) => "checking",
            Self::Fetching { .. } => "fetching",
            Self::Current => "current",
            Self::Failed(_) => "failed",
            Self::Installed => "installed",
        }
    }

    fn status(&self) -> String {
        match self {
            Self::Idle => t("No checks yet"),
            Self::Checking => t("Checking for Updates…"),
            Self::Available(offer) => {
                call("t", "Update available · %@", &super::size_label(offer.size))
            }
            Self::Fetching { percent: 100, .. } => t("Verifying Download…"),
            Self::Fetching { percent, .. } => call("t", "Downloading · %@", &format!("{percent}%")),
            Self::Current => t("Resources up to date"),
            Self::Failed(_) => t("Resource update failed. Try again."),
            Self::Installed => t("Resources updated"),
        }
    }

    fn start_check(&mut self) -> bool {
        if matches!(self, Self::Checking | Self::Fetching { .. }) {
            return false;
        }
        *self = Self::Checking;
        true
    }

    fn checked(&mut self, result: Result<Option<model::Offer>, ()>) {
        if matches!(self, Self::Checking) {
            *self = match result {
                Ok(Some(offer)) => Self::Available(offer),
                Ok(None) => Self::Current,
                Err(()) => Self::Failed(None),
            };
        }
    }

    fn downloading(&self) -> bool {
        matches!(self, Self::Fetching { .. })
    }

    fn start_download(&mut self, retry: bool) -> Option<(model::Offer, Arc<AtomicBool>)> {
        let offer = match (&*self, retry) {
            (Self::Available(offer), false) | (Self::Failed(Some(offer)), true) => offer.clone(),
            _ => return None,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        *self = Self::Fetching {
            offer: offer.clone(),
            cancel: Arc::clone(&cancel),
            percent: 0,
        };
        Some((offer, cancel))
    }

    fn cancel(&self) -> bool {
        match self {
            Self::Fetching { cancel, .. } => !cancel.swap(true, Ordering::AcqRel),
            _ => false,
        }
    }

    fn download_finished(&mut self, result: Result<(), ()>) {
        if let Self::Fetching { offer, cancel, .. } = self {
            *self = match result {
                Ok(()) => Self::Installed,
                Err(()) if cancel.load(Ordering::Acquire) => Self::Available(offer.clone()),
                Err(()) => Self::Failed(Some(offer.clone())),
            };
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State::Idle) };
}

pub(super) fn view() -> Value {
    STATE.with_borrow(
        |state| json!({"kind": "model", "phase": state.phase(), "status": state.status()}),
    )
}

pub(super) fn downloading() -> bool {
    STATE.with_borrow(State::downloading)
}

pub(super) fn cancel() {
    if STATE.with_borrow(State::cancel) {
        render("");
    }
}

pub(super) fn shutdown() {
    STATE.with_borrow(State::cancel);
    STATE.set(State::Idle);
}

pub(super) fn check() {
    if !STATE.with_borrow_mut(State::start_check) {
        return;
    }
    render("");
    thread::spawn(|| {
        let result = model::check();
        on_main(move || {
            STATE.with_borrow_mut(|state| state.checked(result));
            render("");
        });
    });
}

pub(super) fn retry() {
    if STATE.with_borrow(|state| matches!(state, State::Failed(None))) {
        check();
    } else {
        download(true);
    }
}

pub(super) fn download(retry: bool) {
    let Some((offer, cancel)) = STATE.with_borrow_mut(|state| state.start_download(retry)) else {
        return;
    };
    render("");
    thread::spawn(move || {
        let mut last = 0;
        let result = model::install(offer, |value| {
            if cancel.load(Ordering::Acquire) {
                return false;
            }
            if value != last {
                last = value;
                let worker = Arc::clone(&cancel);
                on_main(move || {
                    let changed = STATE.with_borrow_mut(|state| {
                        if let State::Fetching {
                            cancel, percent, ..
                        } = state
                            && Arc::ptr_eq(cancel, &worker)
                            && !cancel.load(Ordering::Acquire)
                        {
                            *percent = value;
                            return true;
                        }
                        false
                    });
                    if changed {
                        render("");
                    }
                });
            }
            true
        });
        on_main(move || {
            STATE.with_borrow_mut(|state| state.download_finished(result));
            render("");
            super::download_finished();
        });
    });
}

#[cfg(test)]
mod tests {
    use super::State;
    use crate::update::model::sample_offer;
    use std::sync::atomic::Ordering;

    #[test]
    fn checking_only_offers_a_model_until_the_user_starts_the_download() {
        let mut state = State::Idle;
        assert!(state.start_check());
        state.checked(Ok(Some(sample_offer())));
        assert_eq!(state.phase(), "available");
        assert!(!state.downloading());

        assert!(state.start_download(false).is_some());
        assert_eq!(state.phase(), "fetching");
        assert!(state.downloading());
        assert!(!state.start_check());
    }

    #[test]
    fn cancellation_reoffers_the_model_only_after_the_worker_finishes() {
        let mut state = State::Idle;
        assert!(state.start_check());
        state.checked(Ok(Some(sample_offer())));
        let (_, cancel) = state.start_download(false).unwrap();

        assert!(state.cancel());
        assert!(cancel.load(Ordering::Acquire));
        assert!(state.downloading());
        assert!(state.start_download(false).is_none());
        state.download_finished(Err(()));
        assert_eq!(state.phase(), "available");
        assert!(state.start_download(false).is_some());
    }
}
