use regex_lite::Regex;
use std::{
    ffi::{CStr, CString, c_char},
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::{
        LazyLock, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const MAX_INPUT_BYTES: usize = 4096;
const TOKEN_PREFIX: &str = "__PP_";
const END_OF_TEXT: &str = "[end of text]";
const MODEL_TIMEOUT: Duration = Duration::from_secs(90);
const POLL_INTERVAL: Duration = Duration::from_millis(35);

static PROTECTED_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?s:\x60{3}.*?\x60{3})|\x60{2}[^\x60\r\n]+\x60{2}|\x60[^\x60\r\n]+\x60"#,
        r#"|(?i:https?://|www\.)[^[:space:]\u{00A0}\u{3000}<>()\[\]{}"'⟨⟩，。！？；：、\x60]+"#,
        r#"|[A-Za-z0-9._%+-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?"#,
        r#"(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)+\b"#,
    ))
    .expect("valid protected text pattern")
});

static REQUEST: AtomicU64 = AtomicU64::new(0);
static WORKER: Mutex<()> = Mutex::new(());

#[unsafe(no_mangle)]
pub extern "C" fn pp_next() -> u64 {
    REQUEST.fetch_add(1, Ordering::SeqCst).wrapping_add(1)
}

fn mask(input: &str) -> (String, Vec<(&str, String)>) {
    let mut items = vec![];
    let mut masked = String::new();
    let mut start = 0;
    for m in PROTECTED_TEXT.find_iter(input) {
        let literal = m.as_str().trim_end_matches(['.', ',', '!', '?', ';', ':']);
        let token = format!("{TOKEN_PREFIX}{}__", items.len());
        masked.push_str(&input[start..m.start()]);
        masked.push_str(&token);
        items.push((literal, token));
        start = m.start() + literal.len();
    }
    masked.push_str(&input[start..]);
    (masked, items)
}

fn run(id: u64, root: &Path, text: &str, lang: &str) -> Option<String> {
    let _lock = WORKER.lock().ok()?;
    let stale = || REQUEST.load(Ordering::SeqCst) != id;
    if stale() || text.len() > MAX_INPUT_BYTES || text.contains(TOKEN_PREFIX) || text.contains("<|")
    {
        return None;
    }
    let (input, items) = mask(text);
    if matches!(items.as_slice(), [(literal, _)] if *literal == text) {
        return Some(text.into());
    }
    let lower = input.to_lowercase();
    let glossary = if lang == "Chinese" && lower.contains("transaction") && lower.contains("commit")
    {
        "Reference the following translations:\ncommit translates to 提交\ntransaction translates to 事务\n\n"
    } else {
        ""
    };
    let prompt = format!(
        "{glossary}Translate the following text into {lang}. Note that you should only output the translated result without any additional explanation:\n\n{input}"
    );
    let raw = run_engine(root, &prompt, stale)?;
    let mut result = raw.trim().strip_suffix(END_OF_TEXT)?.trim().to_owned();
    for (literal, token) in items {
        if result.matches(&token).count() != 1 {
            return None;
        }
        result = result.replace(&token, literal);
    }
    (!result.is_empty() && !result.contains(TOKEN_PREFIX)).then_some(result)
}

fn run_engine(root: &Path, prompt: &str, stale: impl Fn() -> bool) -> Option<String> {
    let mut child = Command::new(root.join("bin/llama-completion"))
        .arg("-m")
        .arg(root.join("model.gguf"))
        .args([
            "--offline",
            "--no-warmup",
            "-st",
            "--jinja",
            "--no-display-prompt",
            "-cnv",
            "--simple-io",
            "--color",
            "off",
            "-c",
            "2048",
            "-n",
            "640",
            "-t",
            "4",
            "--temp",
            "0.7",
            "--top-p",
            "0.6",
            "--top-k",
            "20",
            "--repeat-penalty",
            "1.05",
            "--seed",
            "42",
            "-f",
            "/dev/stdin",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut output = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut s = String::new();
        output.read_to_string(&mut s).ok().map(|_| s)
    });
    let written = child.stdin.take()?.write_all(prompt.as_bytes()).is_ok();
    let start = Instant::now();
    let success = loop {
        if !written || stale() || start.elapsed() > MODEL_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            break false;
        }
        match child.try_wait() {
            Ok(Some(exit)) => break exit.success(),
            Ok(None) => thread::sleep(POLL_INTERVAL),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let raw = reader.join().ok()??;
    (success && !stale()).then_some(raw)
}

/// Returns a new translation or null if the request cannot complete.
///
/// # Safety
/// Each non-null pointer must refer to a readable NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pp_translate(
    id: u64,
    dir: *const c_char,
    text: *const c_char,
    lang: *const c_char,
) -> *mut c_char {
    if dir.is_null() || text.is_null() || lang.is_null() {
        return std::ptr::null_mut();
    }

    let call = || {
        let [dir, text, lang] =
            [dir, text, lang].map(|ptr| unsafe { CStr::from_ptr(ptr) }.to_str().ok());
        CString::new(run(id, Path::new(dir?), text?, lang?)?)
            .ok()
            .map(CString::into_raw)
    };
    std::panic::catch_unwind(call)
        .ok()
        .flatten()
        .unwrap_or(std::ptr::null_mut())
}

/// # Safety
/// Release a non-null result of pp_translate exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pp_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}

#[cfg(all(test, unix))]
mod tests;
