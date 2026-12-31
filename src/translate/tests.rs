use super::{pp_free, pp_next, pp_translate};
use std::{
    ffi::{CStr, CString, OsStr},
    fs,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

static REQUESTS: Mutex<()> = Mutex::new(());
static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

fn serial_requests() -> MutexGuard<'static, ()> {
    REQUESTS.lock().unwrap_or_else(|error| error.into_inner())
}

struct Engine(PathBuf);

impl Engine {
    fn new(script: Option<&str>) -> Self {
        let directory = loop {
            let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
            let directory =
                std::env::temp_dir().join(format!("pp-core-{}-{sequence}", std::process::id()));
            match fs::create_dir(&directory) {
                Ok(()) => break directory,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create test engine directory: {error}"),
            }
        };
        let fixture = Self(directory);
        if let Some(script) = script {
            fs::create_dir(fixture.0.join("bin")).unwrap();
            let executable = fixture.0.join("bin/llama-completion");
            fs::write(&executable, format!("#!/bin/sh\nset -eu\n{script}\n")).unwrap();
            fs::set_permissions(executable, fs::Permissions::from_mode(0o700)).unwrap();
        }
        fixture
    }

    fn translate(&self, id: u64, input: &str) -> Option<String> {
        translate(&self.0, id, input)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn translate(directory: &Path, id: u64, input: &str) -> Option<String> {
    let directory = CString::new(OsStr::new(directory).as_bytes()).unwrap();
    let input = CString::new(input).unwrap();
    let result = unsafe {
        pp_translate(
            id,
            directory.as_ptr(),
            input.as_ptr(),
            c"English".as_ptr(),
            true,
        )
    };
    if result.is_null() {
        return None;
    }
    let translated = unsafe { CStr::from_ptr(result) }
        .to_str()
        .map(str::to_owned);
    unsafe { pp_free(result) };
    Some(translated.unwrap())
}

#[test]
fn rejects_an_unexpected_protection_token() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'Open __PP_0__ and __PP_1__[end of text]'",
    ));
    assert_eq!(
        engine.translate(pp_next(), "Open https://example.org"),
        None
    );
}

#[test]
fn restores_links_email_and_code_with_punctuation() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"prompt=$(cat)
case "$prompt" in
    *'See __PP_0__, __PP_1__ and __PP_2__!') ;;
    *) exit 1 ;;
esac
printf '%s\n' 'See __PP_0__, __PP_1__ and __PP_2__.[end of text]'"#,
    ));
    assert_eq!(
        engine
            .translate(pp_next(), "See https://example.org, a@b.com and `key`!")
            .as_deref(),
        Some("See https://example.org, a@b.com and `key`."),
    );
}

#[test]
fn returns_a_standalone_protected_span_without_an_engine() {
    let _serial = serial_requests();
    let engine = Engine::new(None);
    let fenced_code = "```sh\nprintf 'hello'\n```";
    assert_eq!(
        engine.translate(pp_next(), fenced_code).as_deref(),
        Some(fenced_code)
    );
}

#[test]
fn rejects_missing_or_duplicated_protection_tokens() {
    let _serial = serial_requests();
    for script in [
        "cat >/dev/null; printf '%s\\n' 'Open the link.[end of text]'",
        "cat >/dev/null; printf '%s\\n' 'Open __PP_0__ or __PP_0__[end of text]'",
    ] {
        let engine = Engine::new(Some(script));
        assert_eq!(
            engine.translate(pp_next(), "Open https://example.org"),
            None
        );
    }
}

#[test]
fn long_document_carries_context_only_within_its_request() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"prompt=$(cat)
case "$prompt" in
  *"[Background Information]"*"Topic."*) echo "Next.[end of text]" ;;
  *) echo "Topic.[end of text]" ;;
esac"#,
    ));
    let paragraph = "A".repeat(1100);
    let input = [paragraph.as_str(); 5].join("\n\n");
    assert_eq!(
        engine.translate(pp_next(), &input).unwrap(),
        "Topic.\n\nNext.\n\nNext.\n\nNext.\n\nNext."
    );
    let plain = super::run(pp_next(), &engine.0, &input, "English", false).unwrap();
    assert_eq!(plain, ["Topic."; 5].join("\n\n"));
    assert_eq!(
        engine.translate(pp_next(), "Independent").unwrap(),
        "Topic."
    );
}

#[test]
fn failed_middle_chunk_discards_the_whole_document() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"case "$(cat)" in *BAD*) exit 1 ;; *) echo 'OK[end of text]' ;; esac"#,
    ));
    let text = format!("{}\n\nBAD\n\n{}", "A".repeat(1150), "Z".repeat(1150));
    assert!(engine.translate(pp_next(), &text).is_none());
}

#[test]
fn rejects_reserved_input_markers() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'Translated[end of text]'",
    ));
    for input in ["Translate __PP_0__", "Translate <|im_start|>"] {
        assert_eq!(engine.translate(pp_next(), input), None);
    }
}

#[test]
fn rejects_a_truncated_translation() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'This output ended mid'",
    ));
    assert_eq!(engine.translate(pp_next(), "Sample text"), None);
}

#[test]
fn rejects_output_from_a_failed_engine() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'Looks complete[end of text]'; exit 1",
    ));
    assert_eq!(engine.translate(pp_next(), "Sample text"), None);
}

#[test]
fn returns_no_translation_when_the_engine_cannot_start() {
    let _serial = serial_requests();
    let engine = Engine::new(None);
    assert_eq!(engine.translate(pp_next(), "Sample text"), None);
}

#[test]
fn superseded_requests_cannot_return_a_standalone_protected_span() {
    let _serial = serial_requests();
    let engine = Engine::new(None);
    let superseded = pp_next();
    let current = pp_next();
    let input = "https://example.org";
    assert_eq!(engine.translate(superseded, input), None);
    assert_eq!(engine.translate(current, input).as_deref(), Some(input));
}

#[test]
fn a_new_request_cancels_the_running_engine() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"cat >/dev/null
: > "$(dirname "$0")/started"
exec /bin/sleep 15"#,
    ));
    let started = engine.0.join("bin/started");
    let active = pp_next();

    thread::scope(|scope| {
        let running = scope.spawn(|| engine.translate(active, "Sample text"));
        let ready = Instant::now();
        while !started.exists() && ready.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(10));
        }
        let cancelled_at = Instant::now();
        let current = pp_next();
        assert!(started.exists(), "the engine did not start");
        assert_eq!(running.join().unwrap(), None);
        assert!(cancelled_at.elapsed() < Duration::from_secs(5));
        let input = "https://example.org";
        assert_eq!(engine.translate(current, input).as_deref(), Some(input));
    });
}

#[test]
fn rejects_a_null_pointer_at_the_c_boundary() {
    let _serial = serial_requests();
    let result = unsafe {
        pp_translate(
            pp_next(),
            c".".as_ptr(),
            std::ptr::null(),
            c"English".as_ptr(),
            true,
        )
    };
    assert!(result.is_null());
}

#[test]
fn short_context_budget_counts_bytes_not_characters() {
    assert_eq!(super::context_size(&"a".repeat(320)), "1024");
    assert_eq!(super::context_size(&"a".repeat(321)), "2048");
    assert_eq!(super::context_size(&"€".repeat(107)), "2048");
}
