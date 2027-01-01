use std::cell::{Cell, RefCell};

const MICROPHONE: &str =
    "Allow PP to use the microphone in System Settings › Privacy & Security › Microphone.";
const SPEECH: &str = "Allow PP to use speech recognition in System Settings › Privacy & Security › Speech Recognition.";
const UNSUPPORTED_LOCALE: &str = "This Mac does not support on-device dictation for %@.";
const UNAVAILABLE: &str = "On-device dictation for %@ is currently unavailable.";
const NO_MICROPHONE: &str = "No microphone is available. Check Sound Input in System Settings.";
const STOPPED_EARLY: &str = "Dictation stopped before the microphone started recording.";
const NO_SPEECH: &str = "No speech was recognized.";
const TIMED_OUT: &str = "On-device dictation timed out. Try again.";
const FAILED: &str = "On-device dictation failed. Try again.";

const RECORDING_LIMIT_MS: u64 = 60_000;
const FINALIZATION_LIMIT_MS: u64 = 5_000;

type AuthorizationDone = fn(Result<(), String>);
type DictationDone = fn(Result<String, String>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Permission {
    Microphone = 0,
    Speech = 1,
}

impl Permission {
    fn error(self) -> &'static str {
        match self {
            Self::Microphone => MICROPHONE,
            Self::Speech => SPEECH,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PermissionStatus {
    Pending,
    Granted,
    Denied,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Starting,
    Recording,
    Finishing,
}

struct Session {
    id: u64,
    phase: Phase,
    started: fn(),
    partial: fn(String),
    done: DictationDone,
}

// The UI, scheduler, and native callbacks all enter here on the main thread.
thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    static AUTHORIZATION: RefCell<Vec<AuthorizationDone>> = const { RefCell::new(Vec::new()) };
}

pub fn authorized() -> bool {
    denied_permission().is_none()
}

pub fn authorize(done: AuthorizationDone) {
    let first = AUTHORIZATION.with_borrow_mut(|callbacks| {
        callbacks.push(done);
        callbacks.len() == 1
    });
    if first {
        continue_authorization();
    }
}

pub fn locales() -> Vec<String> {
    audio::locales()
}

fn denied_permission() -> Option<Permission> {
    [Permission::Microphone, Permission::Speech]
        .into_iter()
        .find(|&permission| audio::permission(permission) != PermissionStatus::Granted)
}

/// A newly denied request ends quietly. Only a subsequent menu click opens Settings.
pub fn blocked_section() -> Option<&'static str> {
    let missing = denied_permission()?;
    if audio::permission(missing) != PermissionStatus::Denied {
        return None;
    }
    Some(match missing {
        Permission::Microphone => "Privacy_Microphone",
        Permission::Speech => "Privacy_SpeechRecognition",
    })
}

fn continue_authorization() {
    match denied_permission() {
        Some(permission) if audio::permission(permission) == PermissionStatus::Pending => {
            audio::request_permission(permission);
        }
        Some(permission) => finish_authorization(Err(permission.error().into())),
        None => finish_authorization(Ok(())),
    }
}

fn permission_changed_result(permission: Permission, granted: bool) {
    if granted {
        continue_authorization();
    } else {
        finish_authorization(Err(permission.error().into()));
    }
}

fn finish_authorization(result: Result<(), String>) {
    let callbacks = AUTHORIZATION.with_borrow_mut(std::mem::take);
    for done in callbacks {
        done(result.clone());
    }
}

/// Each partial transcript replaces the previous preview for the recording.
pub fn start(
    locale: &str,
    can_start: fn() -> bool,
    started: fn(),
    partial: fn(String),
    done: DictationDone,
) {
    cancel();
    let id = NEXT.with(|next| next.replace(next.get().wrapping_add(1)));
    SESSION.set(Some(Session {
        id,
        phase: Phase::Starting,
        started,
        partial,
        done,
    }));
    let locale = locale.to_owned();
    later(0, move || begin_recording(id, &locale, can_start));
}

fn capture_result(status: u8) -> Result<(), &'static str> {
    match status {
        0 => Ok(()),
        1 => Err(UNSUPPORTED_LOCALE),
        2 => Err(UNAVAILABLE),
        3 => Err(NO_MICROPHONE),
        _ => Err(FAILED),
    }
}

fn begin_recording(id: u64, locale: &str, can_start: fn() -> bool) {
    if !is_in_phase(id, Phase::Starting) {
        return;
    }
    if let Some(permission) = denied_permission() {
        complete(id, Err(permission.error().into()));
        return;
    }
    if !can_start() {
        complete(id, Err(STOPPED_EARLY.into()));
        return;
    }
    if let Err(error) = audio::start(id, locale) {
        complete(id, Err(error.into()));
        return;
    }
    let started = SESSION.with_borrow_mut(|session| {
        let current = session.as_mut().expect("the audio bridge queues callbacks");
        current.phase = Phase::Recording;
        current.started
    });
    later(RECORDING_LIMIT_MS, move || {
        if is_in_phase(id, Phase::Recording) {
            stop();
        }
    });
    started();
}

pub fn stop() {
    let state = SESSION.with_borrow_mut(|session| {
        session.as_mut().map(|current| {
            let phase = current.phase;
            if phase == Phase::Recording {
                current.phase = Phase::Finishing;
            }
            (current.id, phase)
        })
    });
    match state {
        Some((id, Phase::Starting)) => complete(id, Err(STOPPED_EARLY.into())),
        Some((id, Phase::Recording)) => {
            audio::finish();
            crate::app::dictation_finishing();
            later(FINALIZATION_LIMIT_MS, move || {
                if is_in_phase(id, Phase::Finishing) {
                    complete(id, Err(TIMED_OUT.into()));
                }
            });
        }
        Some((_, Phase::Finishing)) | None => {}
    }
}

pub fn cancel() {
    if SESSION.take().is_some() {
        audio::cancel();
    }
}

fn is_in_phase(id: u64, phase: Phase) -> bool {
    SESSION.with_borrow(|session| {
        session
            .as_ref()
            .is_some_and(|current| current.id == id && current.phase == phase)
    })
}

fn recognition_event(id: u64, transcript: Option<&str>, final_result: bool, failed: bool) {
    if let Some(text) = transcript.filter(|_| final_result) {
        let text = text.trim();
        let result = if text.is_empty() {
            Err(NO_SPEECH.into())
        } else {
            Ok(text.into())
        };
        complete(id, result);
    } else if failed {
        complete(id, Err(FAILED.into()));
    } else if let Some(text) = transcript {
        let partial = SESSION.with_borrow(|session| {
            session
                .as_ref()
                .filter(|current| current.id == id && current.phase == Phase::Recording)
                .map(|current| current.partial)
        });
        if let Some(partial) = partial {
            partial(text.trim().into());
        }
    }
}

fn complete(id: u64, result: Result<String, String>) {
    let current = SESSION.with_borrow_mut(|session| {
        if session.as_ref().is_some_and(|current| current.id == id) {
            session.take()
        } else {
            None
        }
    });
    if let Some(current) = current {
        audio::cancel();
        (current.done)(result);
    }
}

#[cfg(not(test))]
use crate::platform::later;

#[cfg(not(test))]
mod audio {
    use super::*;
    use std::ffi::{CStr, CString, c_char, c_void};

    unsafe extern "C" {
        fn pp_mac_audio_permission(kind: u8) -> u8;
        fn pp_mac_audio_request_permission(kind: u8, done: extern "C" fn(u8, bool));
        fn pp_mac_audio_locales(
            context: *mut c_void,
            emit: extern "C" fn(*mut c_void, *const c_char),
        );
        fn pp_mac_audio_start(
            id: u64,
            locale: *const c_char,
            event: extern "C" fn(u64, *const c_char, bool, bool),
        ) -> u8;
        fn pp_mac_audio_finish();
        fn pp_mac_audio_cancel();
    }

    pub(super) fn permission(kind: Permission) -> PermissionStatus {
        match unsafe { pp_mac_audio_permission(kind as u8) } {
            0 => PermissionStatus::Pending,
            1 => PermissionStatus::Granted,
            _ => PermissionStatus::Denied,
        }
    }

    pub(super) fn request_permission(kind: Permission) {
        unsafe { pp_mac_audio_request_permission(kind as u8, permission_changed) }
    }

    extern "C" fn permission_changed(kind: u8, granted: bool) {
        let permission = if kind == 0 {
            Permission::Microphone
        } else {
            Permission::Speech
        };
        permission_changed_result(permission, granted);
    }

    pub(super) fn locales() -> Vec<String> {
        let mut values = Vec::new();
        unsafe { pp_mac_audio_locales((&mut values as *mut Vec<String>).cast(), add_locale) };
        values.sort_unstable();
        values
    }

    extern "C" fn add_locale(context: *mut c_void, value: *const c_char) {
        // Swift invokes this synchronously while both the buffer and C string are alive.
        let values = unsafe { &mut *context.cast::<Vec<String>>() };
        let value = unsafe { CStr::from_ptr(value) };
        values.push(value.to_string_lossy().into_owned());
    }

    pub(super) fn start(id: u64, locale: &str) -> Result<(), &'static str> {
        let locale = CString::new(locale).map_err(|_| UNSUPPORTED_LOCALE)?;
        capture_result(unsafe { pp_mac_audio_start(id, locale.as_ptr(), recognition) })
    }

    extern "C" fn recognition(id: u64, text: *const c_char, final_result: bool, failed: bool) {
        // The native bridge keeps the UTF-8 buffer alive until this callback returns.
        let transcript =
            (!text.is_null()).then(|| unsafe { CStr::from_ptr(text) }.to_string_lossy());
        recognition_event(id, transcript.as_deref(), final_result, failed);
    }

    pub(super) fn finish() {
        unsafe { pp_mac_audio_finish() }
    }

    pub(super) fn cancel() {
        unsafe { pp_mac_audio_cancel() }
    }
}

#[cfg(test)]
use tests::{audio, later};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn only_previously_denied_permissions_route_to_settings() {
        use PermissionStatus::*;
        for (statuses, expected) in [
            ([Pending, Denied], None),
            ([Denied, Pending], Some("Privacy_Microphone")),
            ([Granted, Denied], Some("Privacy_SpeechRecognition")),
            ([Granted, Granted], None),
        ] {
            PERMISSIONS.set(statuses);
            assert_eq!(blocked_section(), expected);
        }
        assert!(EVENTS.with_borrow(|events| events.is_empty()));
    }

    type Scheduled = (u64, Box<dyn FnOnce()>);

    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        Started,
        Partial(String),
        Done(Result<String, String>),
        RequestedMicrophone,
        RequestedSpeech,
        Authorized(Result<(), String>),
        Captured(u64),
        Stopped,
        Closed,
    }

    thread_local! {
        static START_STATUS: Cell<u8> = const { Cell::new(0) };
        static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
        static TASKS: RefCell<VecDeque<Scheduled>> = const { RefCell::new(VecDeque::new()) };
        static PERMISSIONS: Cell<[PermissionStatus; 2]> = const { Cell::new([PermissionStatus::Granted; 2]) };
    }

    pub(super) fn later(delay_ms: u64, task: impl FnOnce() + 'static) {
        TASKS.with_borrow_mut(|tasks| tasks.push_back((delay_ms, Box::new(task))));
    }

    fn run_scheduled(delay_ms: u64) {
        let task = TASKS.with_borrow_mut(|tasks| {
            let index = tasks
                .iter()
                .position(|(delay, _)| *delay == delay_ms)
                .unwrap();
            tasks.remove(index).unwrap().1
        });
        task();
    }

    pub(super) mod audio {
        use super::*;

        pub(in super::super) fn permission(kind: Permission) -> PermissionStatus {
            PERMISSIONS.with(|permissions| permissions.get()[kind as usize])
        }

        pub(in super::super) fn request_permission(kind: Permission) {
            emit(match kind {
                Permission::Microphone => Event::RequestedMicrophone,
                Permission::Speech => Event::RequestedSpeech,
            });
        }

        pub(in super::super) fn locales() -> Vec<String> {
            vec!["en-US".into()]
        }

        pub(in super::super) fn start(id: u64, _: &str) -> Result<(), &'static str> {
            let result = capture_result(START_STATUS.get());
            if result.is_ok() {
                emit(Event::Captured(id));
            }
            result
        }

        pub(in super::super) fn finish() {
            emit(Event::Stopped);
        }

        pub(in super::super) fn cancel() {
            emit(Event::Closed);
        }
    }

    fn emit(event: Event) {
        EVENTS.with_borrow_mut(|events| events.push(event));
    }

    fn events() -> Vec<Event> {
        EVENTS.with_borrow_mut(std::mem::take)
    }

    fn started() {
        emit(Event::Started);
    }

    fn partial(text: String) {
        emit(Event::Partial(text));
    }

    fn done(result: Result<String, String>) {
        emit(Event::Done(result));
    }

    fn authorization_done(result: Result<(), String>) {
        emit(Event::Authorized(result));
    }

    #[test]
    fn changed_focus_before_microphone_start_cancels_without_capture() {
        start("en-US", || false, started, partial, done);
        run_scheduled(0);
        assert_eq!(
            events(),
            [Event::Closed, Event::Done(Err(STOPPED_EARLY.into()))]
        );
    }

    fn start_recording() -> u64 {
        start("en-US", || true, started, partial, done);
        run_scheduled(0);
        match events().as_slice() {
            [Event::Captured(id), Event::Started] => *id,
            actual => panic!("unexpected start events: {actual:?}"),
        }
    }

    #[test]
    fn authorization_requests_microphone_then_speech_and_delivers_denial() {
        PERMISSIONS.set([PermissionStatus::Pending; 2]);
        assert!(!authorized());
        assert_eq!(locales(), ["en-US"]);
        authorize(authorization_done);
        authorize(authorization_done);
        assert_eq!(events(), [Event::RequestedMicrophone]);

        PERMISSIONS.set([PermissionStatus::Granted, PermissionStatus::Pending]);
        permission_changed_result(Permission::Microphone, true);
        assert_eq!(events(), [Event::RequestedSpeech]);

        PERMISSIONS.set([PermissionStatus::Granted, PermissionStatus::Denied]);
        permission_changed_result(Permission::Speech, false);
        assert_eq!(
            events(),
            [
                Event::Authorized(Err(SPEECH.into())),
                Event::Authorized(Err(SPEECH.into()))
            ]
        );
    }

    #[test]
    fn starting_without_permissions_never_prompts() {
        PERMISSIONS.set([PermissionStatus::Pending; 2]);
        start("en-US", || true, started, partial, done);
        run_scheduled(0);
        assert_eq!(
            events(),
            [Event::Closed, Event::Done(Err(MICROPHONE.into()))]
        );
    }

    #[test]
    fn unsuccessful_native_start_reports_the_reason_without_starting_a_session() {
        for (status, error) in [
            (1, UNSUPPORTED_LOCALE),
            (2, UNAVAILABLE),
            (3, NO_MICROPHONE),
            (4, FAILED),
        ] {
            START_STATUS.set(status);
            start("en-US", || true, started, partial, done);
            run_scheduled(0);
            assert_eq!(events(), [Event::Closed, Event::Done(Err(error.into()))]);
        }
    }

    #[test]
    fn stop_before_recording_does_not_open_the_microphone() {
        start("en-US", || true, started, partial, done);
        stop();
        run_scheduled(0);
        assert_eq!(
            events(),
            [Event::Closed, Event::Done(Err(STOPPED_EARLY.into()))]
        );
    }

    #[test]
    fn partials_are_replacement_snapshots_until_stop_then_final_is_delivered_once() {
        let id = start_recording();
        recognition_event(id, Some("  bonjour à tous"), false, false);
        recognition_event(id, Some("bonjour"), false, false);
        recognition_event(id, Some(""), false, false);
        assert_eq!(
            events(),
            [
                Event::Partial("bonjour à tous".into()),
                Event::Partial("bonjour".into()),
                Event::Partial(String::new()),
            ]
        );
        stop();
        stop();
        recognition_event(id, Some("queued partial"), false, false);
        assert_eq!(events(), [Event::Stopped]);

        recognition_event(id, Some("  bonjour 🎙️\n"), true, true);
        recognition_event(id, Some("duplicate final"), true, false);
        run_scheduled(FINALIZATION_LIMIT_MS);
        run_scheduled(RECORDING_LIMIT_MS);
        assert_eq!(
            events(),
            [Event::Closed, Event::Done(Ok("bonjour 🎙️".into()))]
        );
    }

    #[test]
    fn recording_and_finalization_have_separate_deadlines() {
        let id = start_recording();
        run_scheduled(RECORDING_LIMIT_MS);
        assert_eq!(events(), [Event::Stopped]);
        run_scheduled(FINALIZATION_LIMIT_MS);
        recognition_event(id, Some("late transcript"), true, false);
        assert_eq!(
            events(),
            [Event::Closed, Event::Done(Err(TIMED_OUT.into()))]
        );
    }

    #[test]
    fn replacement_ignores_callbacks_and_deadlines_from_the_previous_recording() {
        let old = start_recording();
        stop();
        assert_eq!(events(), [Event::Stopped]);
        cancel();
        assert_eq!(events(), [Event::Closed]);

        let current = start_recording();
        recognition_event(old, Some("old partial"), false, false);
        recognition_event(old, Some("old"), true, false);
        run_scheduled(FINALIZATION_LIMIT_MS);
        run_scheduled(RECORDING_LIMIT_MS);
        assert!(events().is_empty());

        recognition_event(current, Some(" \n "), true, false);
        assert_eq!(
            events(),
            [Event::Closed, Event::Done(Err(NO_SPEECH.into()))]
        );
    }
}
