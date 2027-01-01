//! Read attested senses in the source language and translate their English glosses locally.
use crate::update::dictionaries::{self, BUNDLED};
use std::{cmp::Ordering, fs::File, os::unix::fs::FileExt, path::Path};

pub fn for_source(root: &Path, text: &str, source: &str) -> Option<String> {
    if text.len() > 256 || text.trim().contains(char::is_whitespace) {
        return None;
    }
    let code = dictionaries::canonical(source).unwrap_or_default();
    let read = |lang: &str| {
        if lang == "en" {
            return lookup(root, text);
        }
        let path = if BUNDLED.contains(&lang) {
            root.join("dictionaries").join(format!("{lang}.bin"))
        } else {
            dictionaries::verified(lang)?
        };
        read_entry(&path, text)
    };
    if !code.is_empty()
        && let Some(note) = read(code)
    {
        return Some(note);
    }
    // Short words are frequently misidentified. Prefer a matching English headword,
    // then accept an unambiguous match from the remaining dictionaries.
    if code != "en"
        && let Some(note) = read("en")
    {
        return Some(note);
    }
    let mut matches = BUNDLED
        .into_iter()
        .chain(dictionaries::extra_codes())
        .filter(|&lang| lang != "en" && lang != code)
        .filter_map(read);
    let only = matches.next()?;
    matches.next().is_none().then_some(only)
}

fn lookup(root: &Path, text: &str) -> Option<String> {
    read_entry(&root.join("wordnet.bin"), text)
}

fn read_entry(path: &Path, text: &str) -> Option<String> {
    if text.len() > 256 {
        return None;
    }
    let text = text.trim();
    if text.is_empty() || text.contains(char::is_whitespace) {
        return None;
    }
    let file = File::open(path).ok()?;
    // Some headwords include punctuation, for example "a.m." and "'tween".
    let key = text.to_lowercase();
    if let Some(note) = find(&file, &key) {
        return Some(note);
    }
    let word = key.trim_matches([
        '"', '\'', '‘', '’', '“', '”', '«', '»', '「', '」', '(', ')', '.', ',', '!', '?', '。',
        '！', '？',
    ]);
    let normalized = word.replace('’', "'");
    if normalized.is_empty() || normalized == key {
        return None;
    }
    find(&file, &normalized)
}

fn find(file: &File, key: &str) -> Option<String> {
    let read = |at, bytes: &mut [u8]| file.read_exact_at(bytes, at).ok();
    let mut count = [0; 4];
    read(0, &mut count)?;
    let mut high = u64::from(u32::from_le_bytes(count));
    let mut low = 0;
    // Each adjacent pair of offsets brackets one UTF-8 row. Keep the rest on disk.
    while low < high {
        let mid = (low + high) / 2;
        let mut offsets = [0; 8];
        read(4 + mid * 4, &mut offsets)?;
        let (start, end) = offsets.split_at(4);
        let start = u32::from_le_bytes(start.try_into().ok()?);
        let end = u32::from_le_bytes(end.try_into().ok()?);
        let len = end.checked_sub(start)?;
        if len > 128 * 1024 {
            return None;
        }
        let mut row = vec![0; len as usize];
        read(start.into(), &mut row)?;
        let (headword, senses) = std::str::from_utf8(&row).ok()?.split_once('\t')?;
        match headword.cmp(key) {
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
            Ordering::Equal => return format_senses(senses),
        }
    }
    None
}

fn format_senses(json: &str) -> Option<String> {
    let senses: Vec<(&str, String)> = serde_json::from_str(json).ok()?;
    let mut lines = Vec::new();
    for (part, definition) in senses {
        let label = match part {
            "n" => "n.",
            "v" => "v.",
            "a" | "s" => "adj.",
            "r" => "adv.",
            other
                if other.len() <= 24
                    && other.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-') =>
            {
                lines.push(format!("{other}. {}", definition.trim()));
                continue;
            }
            _ => continue,
        };
        if !definition.trim().is_empty() {
            lines.push(format!("{label} {}", definition.trim()));
        }
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

// Use full part names so the local translator can translate the labels too.
pub fn localize_from(
    root: &Path,
    notes: &str,
    language: &str,
    offset: usize,
    stale: impl Fn() -> bool,
) -> Option<String> {
    if stale() || notes.trim().is_empty() {
        return None;
    }
    if language == "English" {
        return Some(notes.to_owned());
    }
    let numbered = notes
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let (tag, text) = line.split_once(". ").unwrap_or(("", line));
            let part = match tag {
                "n" => "Noun",
                "v" => "Verb",
                "adj" => "Adjective",
                "adv" => "Adverb",
                "prep" => "Preposition",
                "pron" => "Pronoun",
                "conj" => "Conjunction",
                "intj" => "Interjection",
                "num" => "Numeral",
                "det" => "Determiner",
                "name" | "proper-noun" => "Proper noun",
                "" => "Definition",
                other => other,
            };
            format!("{}. {part}: {text}", offset + i + 1)
        })
        .collect::<Vec<_>>()
        .join("\n");
    let translated = super::run_until(root, &numbered, language, false, stale)?;
    if translated.trim().eq_ignore_ascii_case(numbered.trim()) {
        return None;
    }
    // A model can paraphrase an English gloss instead of translating it.
    if matches!(language, "Chinese" | "Traditional Chinese")
        && !translated
            .chars()
            .any(|c| matches!(c, '㐀'..='䶿' | '一'..='鿿' | '𠀀'..='𲎯'))
    {
        return None;
    }
    Some(translated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_can_be_part_of_the_headword() {
        let root = tempfile::tempdir().unwrap();
        let row = b"a.m.\t[[\"r\",\"before noon\"]]";
        let mut data = Vec::new();
        for field in [1, 12, 12 + row.len()] {
            data.extend((field as u32).to_le_bytes());
        }
        data.extend(row);
        std::fs::write(root.path().join("wordnet.bin"), data).unwrap();
        assert_eq!(
            lookup(root.path(), "A.M.").as_deref(),
            Some("adv. before noon")
        );
        assert_eq!(lookup(root.path(), "a.m"), None);
    }

    #[test]
    fn reads_both_edges_and_preserves_senses_without_a_model() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("wordnet.bin");
        assert_eq!(lookup(root.path(), "bank"), None);
        let rows = [
            "bank\t[[\"n\",\"a financial institution\"],[\"v\",\"to tilt\"]]",
            "short\t[[\"s\",\"brief\"]]",
        ];
        let mut data = Vec::new();
        for field in [2, 16, 16 + rows[0].len(), 16 + rows.concat().len()] {
            data.extend((field as u32).to_le_bytes());
        }
        data.extend(rows.concat().as_bytes());
        std::fs::write(&path, &data).unwrap();
        assert_eq!(
            lookup(root.path(), " “Bank” ").as_deref(),
            Some("n. a financial institution\nv. to tilt")
        );
        assert_eq!(lookup(root.path(), "short!").as_deref(), Some("adj. brief"));
        for missing in ["qzxvbnmzz", "bank on", "", "banks", "银行", "bank\nshort"] {
            assert_eq!(lookup(root.path(), missing), None);
        }
        data[8..12].fill(255);
        std::fs::write(path, data).unwrap();
        assert_eq!(lookup(root.path(), "bank"), None);
    }
}

#[cfg(test)]
#[test]
fn the_detected_source_takes_precedence_over_an_english_homograph() {
    let root = tempfile::tempdir().unwrap();
    let packs = root.path().join("dictionaries");
    std::fs::create_dir(&packs).unwrap();
    for (path, meaning) in [
        (root.path().join("wordnet.bin"), "a conversation"),
        (packs.join("fr.bin"), "a cat"),
    ] {
        let row = format!("chat\t[[\"n\",\"{meaning}\"]]");
        let mut bytes = Vec::new();
        for value in [1, 12, 12 + row.len()] {
            bytes.extend((value as u32).to_le_bytes());
        }
        bytes.extend(row.as_bytes());
        std::fs::write(path, bytes).unwrap();
    }
    assert_eq!(
        for_source(root.path(), "chat", "fr-CA").as_deref(),
        Some("n. a cat")
    );
    assert_eq!(
        for_source(root.path(), "chat", "en").as_deref(),
        Some("n. a conversation")
    );
    assert!(for_source(root.path(), "qzxvbnmzz", "zh").is_none());
}

/// Optional integration check against a disposable copy of the packaged engine.
#[cfg(test)]
#[test]
#[ignore = "requires PP_TEST_GLOSS_ENGINE with the model and dictionaries"]
fn dictionary_localization_with_real_model() {
    let engine = std::path::PathBuf::from(std::env::var_os("PP_TEST_GLOSS_ENGINE").unwrap());
    for (word, source, language) in [
        ("ephemeral", "en", "Chinese"),
        ("ephemeral", "en", "Traditional Chinese"),
        ("resilience", "cs", "Chinese"),
        ("bank", "en", "Spanish"),
        ("ephemeral", "en", "Japanese"),
        ("ephemeral", "en", "French"),
        ("ephemeral", "en", "Korean"),
        ("ephemeral", "en", "Portuguese"),
        ("ephemeral", "en", "Russian"),
        ("你好", "zh", "English"),
        ("你好", "zh", "French"),
        ("韌性", "zh", "English"),
        ("bonjour", "fr", "Chinese"),
        ("hola", "es", "Chinese"),
        ("saudade", "pt", "Chinese"),
        ("привет", "ru", "Chinese"),
        ("ありがとう", "ja", "Chinese"),
        ("학교", "ko", "Chinese"),
    ] {
        let gloss =
            for_source(&engine, word, source).unwrap_or_else(|| panic!("Missing {source} {word}"));
        let first = gloss.lines().take(2).collect::<Vec<_>>().join("\n");
        let output = localize_from(&engine, &first, language, 0, || false)
            .unwrap_or_else(|| panic!("No translation: {word} to {language}"));
        println!("{word} ({language}) {output}");
        if language == "English" {
            assert_eq!(output, first);
        } else {
            assert_ne!(output, first);
        }
        if language.ends_with("Chinese") {
            assert!(output.chars().any(|c| ('一'..='鿿').contains(&c)));
        }
    }
    assert!(for_source(&engine, "qzxvbnmzz", "en").is_none());
}
