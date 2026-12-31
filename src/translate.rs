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

fn run(id: u64, root: &Path, text: &str, lang: &str, context: bool) -> Option<String> {
    let _lock = WORKER.lock().ok()?;
    let stale = || REQUEST.load(Ordering::SeqCst) != id;
    if stale() || text.contains(TOKEN_PREFIX) || text.contains("<|") {
        return None;
    }
    let (input, items) = mask(text);
    let chunks = crate::chunk::split(&input);
    let mut output = String::with_capacity(input.len());
    let mut history = String::new();
    let mut tokens = items.iter().peekable();
    for (index, chunk) in chunks.iter().enumerate() {
        if stale() {
            return None;
        }
        let source = chunk.trim();
        if source.is_empty() {
            output.push_str(chunk);
            continue;
        }
        let mut literals = Vec::new();
        while let Some((literal, token)) = tokens.peek() {
            if !source.contains(token) {
                break;
            }
            literals.push((*literal, token.as_str()));
            tokens.next();
        }
        let start = chunk.len() - chunk.trim_start().len();
        output.push_str(&chunk[..start]);
        if literals.len() == 1 && source == literals[0].1 {
            output.push_str(literals[0].0);
        } else {
            let prompt = prompt_for(source, lang, &history);
            let raw = run_engine(root, &prompt, stale)?;
            let translated = raw.trim().strip_suffix(END_OF_TEXT)?.trim();
            if translated.is_empty() {
                return None;
            }
            if context && index + 1 < chunks.len() {
                history = digest(&history, translated);
            }
            let mut restored = translated.to_owned();
            for (literal, token) in literals {
                if restored.matches(token).count() != 1 {
                    return None;
                }
                restored = restored.replace(token, literal);
            }
            if restored.contains(TOKEN_PREFIX) {
                return None;
            }
            output.push_str(&restored);
        }
        output.push_str(&chunk[start + source.len()..]);
    }
    (!stale() && tokens.next().is_none() && !output.trim().is_empty()).then_some(output)
}

// Extract a topic sentence and the latest sentence. Never send earlier raw literals.
fn digest(previous: &str, translated: &str) -> String {
    let boundary = ['.', '!', '?', '。', '！', '？', '\n'];
    let mut sentences = translated
        .split_inclusive(boundary)
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.contains(TOKEN_PREFIX));
    let Some(first) = sentences.next() else {
        return previous.to_owned();
    };
    let topic = previous.lines().next().unwrap_or(first);
    let recent = sentences.next_back().unwrap_or(first);
    let mut summary: String = topic.chars().take(48).collect();
    if recent != topic {
        summary.push('\n');
        let tail = recent.char_indices().rev().nth(63).map_or(0, |(i, _)| i);
        summary.push_str(&recent[tail..]);
    }
    summary
}

fn prompt_for(input: &str, lang: &str, history: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let glossary = if lang == "Chinese" && lower.contains("transaction") && lower.contains("commit")
    {
        concat!(
            "Reference the following translations:\n",
            include_str!("../Resources/zh-Hans.lproj/Database.txt"),
            "\n"
        )
    } else {
        ""
    };
    if history.is_empty() {
        format!(
            "{glossary}Translate the following text into {lang}. Note that you should only output the translated result without any additional explanation:\n\n{input}"
        )
    } else {
        format!(
            "[Background Information]\n{history}\n\n{glossary}Please translate the following text into {lang}, taking the provided background information into consideration. Only output the translation of the source text.\n\n[Source Text]\n{input}"
        )
    }
}

// Reserve 640 generation tokens and 64 chat-template tokens even for byte fallback.
fn context_size(prompt: &str) -> &'static str {
    if prompt.len() <= 320 {
        "1024"
    } else if prompt.len() <= 1344 {
        "2048"
    } else {
        "3072"
    }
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
            context_size(prompt),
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
    context: bool,
) -> *mut c_char {
    if dir.is_null() || text.is_null() || lang.is_null() {
        return std::ptr::null_mut();
    }

    let call = || {
        let [dir, text, lang] =
            [dir, text, lang].map(|ptr| unsafe { CStr::from_ptr(ptr) }.to_str().ok());
        CString::new(run(id, Path::new(dir?), text?, lang?, context)?)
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
