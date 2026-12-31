//! The bundled notes and GitHub release body share the same language markers.
use std::sync::LazyLock;

pub(super) fn bundled() -> &'static str {
    static NOTES: LazyLock<String> = LazyLock::new(|| {
        let Some(exe) = std::env::current_exe().ok() else {
            return String::new();
        };
        exe.parent()
            .and_then(|dir| dir.parent())
            .and_then(|dir| std::fs::read_to_string(dir.join("Resources/ReleaseNotes.md")).ok())
            .unwrap_or_default()
    });
    &NOTES
}

pub(super) fn localized<'a>(body: &'a str, language: &str) -> &'a str {
    let section = |code: &str| {
        let (_, rest) = body.split_once(&format!("<!-- pp:{code} -->"))?;
        let (text, _) = rest.split_once("<!-- /pp -->")?;
        Some(text.trim()).filter(|text| !text.is_empty() && !text.contains("<!-- pp:"))
    };
    section(language)
        .or_else(|| section("en"))
        .unwrap_or_else(|| {
            if body.contains("<!-- pp:") {
                ""
            } else {
                body.trim()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_body_round_trips_every_language() {
        let output = std::process::Command::new("./scripts/release-notes.sh")
            .arg(concat!("v", env!("CARGO_PKG_VERSION")))
            .output()
            .unwrap();
        assert!(output.status.success());
        let body = String::from_utf8(output.stdout).unwrap();
        let mut sections = std::collections::HashSet::new();
        for language in include_str!("../../docs/languages.txt").lines() {
            let (code, _) = language.split_once('|').unwrap();
            let text = localized(&body, code);
            assert!(text.starts_with("### ✨ "), "{code}");
            assert!(!text.contains("<!--") && !text.contains("<details>"));
            assert!(
                sections.insert(text),
                "Duplicate or fallback notes for {code}"
            );
        }
    }

    #[test]
    fn switches_between_local_and_remote_notes_without_leaking_markup() {
        let body = "<!-- pp:en -->\nFirst\n<!-- /pp -->\n<details>\n<!-- pp:zh-Hant -->\r\nSecond\r\n<!-- /pp -->\n</details>";
        assert_eq!(localized(body, "zh-Hant"), "Second");
        assert_eq!(localized(body, "zh-Hans"), "First");
        assert_eq!(localized("Legacy", "pt"), "Legacy");
        assert_eq!(localized("<!-- pp:en -->broken", "en"), "");
    }
}
