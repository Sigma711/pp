//! Open settings only in response to a menu action. Never poll during ordinary idle time.
use crate::{
    access, app,
    platform::{call, later},
    voice,
};
use std::cell::Cell;

const RETRIES: u8 = 120;
const ACCESSIBILITY: &str = "Privacy_Accessibility";

thread_local! {
    static WATCH:Cell<u8>=const{Cell::new(0)};
}

fn open(section: &str) -> bool {
    call("privacy", section, "") == "1"
}

pub fn accessibility() {
    if access::trusted() {
        app::connect();
        return;
    }
    if !open(ACCESSIBILITY) {
        // Fall back to the standard macOS prompt if the URL handler is unavailable.
        access::request_permission();
    }
    if WATCH.replace(RETRIES) == 0 {
        later(1000, check)
    }
}

fn check() {
    let remaining = WATCH.get();
    if remaining == 0 {
        return;
    }
    let connected = access::trusted() && app::connect();
    let next = remaining_checks(remaining, connected);
    WATCH.set(next);
    if next > 0 {
        later(1000, check)
    }
}

fn remaining_checks(remaining: u8, connected: bool) -> u8 {
    if connected {
        0
    } else {
        remaining.saturating_sub(1)
    }
}

pub fn audio(done: fn(Result<(), String>)) {
    if let Some(section) = voice::blocked_section()
        && open(section)
    {
        return;
    }
    voice::authorize(done);
}

#[test]
fn reconnect_only_while_waiting() {
    assert_eq!(remaining_checks(RETRIES, true), 0);
    assert_eq!(remaining_checks(0, false), 0);
    let mut remaining = RETRIES;
    for _ in 0..RETRIES {
        remaining = remaining_checks(remaining, false)
    }
    assert_eq!(remaining, 0);
}
