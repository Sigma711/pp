use super::{next, run};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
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
        run(id, &self.0, input, "English", true)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn rejects_an_unexpected_protection_token() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'Open __PP_0__ and __PP_1__[end of text]'",
    ));
    assert_eq!(engine.translate(next(), "Open https://example.org"), None);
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
            .translate(next(), "See https://example.org, a@b.com and `key`!")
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
        engine.translate(next(), fenced_code).as_deref(),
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
        assert_eq!(engine.translate(next(), "Open https://example.org"), None);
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
        engine.translate(next(), &input).unwrap(),
        "Topic.\n\nNext.\n\nNext.\n\nNext.\n\nNext."
    );
    let plain = run(next(), &engine.0, &input, "English", false).unwrap();
    assert_eq!(plain, ["Topic."; 5].join("\n\n"));
    assert_eq!(engine.translate(next(), "Independent").unwrap(), "Topic.");
}

#[test]
fn failed_middle_chunk_discards_the_whole_document() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"case "$(cat)" in *BAD*) exit 1 ;; *) echo 'OK[end of text]' ;; esac"#,
    ));
    let text = format!("{}\n\nBAD\n\n{}", "A".repeat(1150), "Z".repeat(1150));
    assert!(engine.translate(next(), &text).is_none());
}

#[test]
fn rejects_reserved_input_markers() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'Translated[end of text]'",
    ));
    for input in ["Translate __PP_0__", "Translate <|im_start|>"] {
        assert_eq!(engine.translate(next(), input), None);
    }
}

#[test]
fn rejects_a_truncated_translation() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'This output ended mid'",
    ));
    assert_eq!(engine.translate(next(), "Sample text"), None);
}

#[test]
fn rejects_output_from_a_failed_engine() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        "cat >/dev/null; printf '%s\\n' 'Looks complete[end of text]'; exit 1",
    ));
    assert_eq!(engine.translate(next(), "Sample text"), None);
}

#[test]
fn returns_no_translation_when_the_engine_cannot_start() {
    let _serial = serial_requests();
    let engine = Engine::new(None);
    assert_eq!(engine.translate(next(), "Sample text"), None);
}

#[test]
fn superseded_requests_cannot_return_a_standalone_protected_span() {
    let _serial = serial_requests();
    let engine = Engine::new(None);
    let superseded = next();
    let current = next();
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
    let active = next();

    thread::scope(|scope| {
        let running = scope.spawn(|| engine.translate(active, "Sample text"));
        let ready = Instant::now();
        while !started.exists() && ready.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(10));
        }
        let cancelled_at = Instant::now();
        let current = next();
        assert!(started.exists(), "the engine did not start");
        assert_eq!(running.join().unwrap(), None);
        assert!(cancelled_at.elapsed() < Duration::from_secs(5));
        let input = "https://example.org";
        assert_eq!(engine.translate(current, input).as_deref(), Some(input));
    });
}

#[test]
fn rejects_input_or_output_with_embedded_nul() {
    let _serial = serial_requests();
    let echo = Engine::new(Some("cat >/dev/null; echo 'OK[end of text]'"));
    assert_eq!(echo.translate(next(), "Before\0after"), None);

    let engine = Engine::new(Some(r"cat >/dev/null; printf 'before\0after[end of text]'"));
    assert_eq!(engine.translate(next(), "Sample text"), None);
}

#[test]
fn passes_the_selected_language_and_preserves_surrounding_whitespace() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"case "$(cat)" in
    *'Translate the following text into French.'*'Hello!') echo 'Bonjour ![end of text]' ;;
    *) exit 1 ;;
esac"#,
    ));
    assert_eq!(
        run(next(), &engine.0, "  Hello!\n", "French", false).as_deref(),
        Some("  Bonjour !\n"),
    );
}

#[test]
fn empty_input_and_an_empty_completed_result_are_not_translations() {
    let _serial = serial_requests();
    let engine = Engine::new(Some("cat >/dev/null; echo '[end of text]'"));
    assert_eq!(engine.translate(next(), ""), None);
    assert_eq!(engine.translate(next(), " \t\n"), None);
    assert_eq!(engine.translate(next(), "Sample text"), None);
}

#[test]
fn short_context_budget_counts_bytes_not_characters() {
    assert_eq!(super::context_size(&"a".repeat(320)), "1024");
    assert_eq!(super::context_size(&"a".repeat(321)), "2048");
    assert_eq!(super::context_size(&"€".repeat(107)), "2048");
}

#[test]
fn dictionary_notes_follow_the_requested_language_and_never_leak_the_original_on_failure() {
    let notes = "adj. lasting a very short time\nn. anything short-lived";
    let translate = |root: &std::path::Path, language| {
        super::gloss::localize_from(root, notes, language, 0, || false)
    };
    let missing = Engine::new(None);
    assert_eq!(translate(&missing.0, "English").as_deref(), Some(notes));
    assert_eq!(translate(&missing.0, "Chinese"), None);
    let english_only = Engine::new(Some(
        "cat >/dev/null; printf 'A brief period of time[end of text]'",
    ));
    for language in ["Chinese", "Traditional Chinese"] {
        assert_eq!(translate(&english_only.0, language), None);
    }
    let engine = Engine::new(Some(
        r#"
        data=$(cat)
        case "$data" in
          *Chinese*"lasting a very short time"*"anything short-lived"*) printf '1. 形容词：持续时间很短\n2. 名词：短命的事物[end of text]' ;;
          *) exit 1 ;;
        esac"#,
    ));
    assert_eq!(
        translate(&engine.0, "Chinese").as_deref(),
        Some("1. 形容词：持续时间很短\n2. 名词：短命的事物")
    );
    assert_eq!(
        super::gloss::localize_from(&engine.0, notes, "Chinese", 0, || true),
        None
    );
}

#[test]
fn short_dictation_preview_does_not_wait_for_gpu_initialization() {
    let _serial = serial_requests();
    let engine = Engine::new(Some(
        r#"cat >/dev/null
case " $* " in
    *" --device none "*) printf 'CPU[end of text]' ;;
    *) printf 'Auto[end of text]' ;;
esac"#,
    ));
    let preview = |text| super::preview(next(), &engine.0, text, "English", true);
    assert_eq!(preview("今天").as_deref(), Some("CPU"));
    assert_eq!(preview(&"今天".repeat(30)).as_deref(), Some("Auto"));
    assert_eq!(engine.translate(next(), "今天").as_deref(), Some("Auto"));
}
