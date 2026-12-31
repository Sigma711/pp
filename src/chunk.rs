const MAX_BYTES: usize = 1200;
const MIN_NATURAL_BREAK: usize = 900;

pub(crate) fn split(mut text: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    while text.len() > MAX_BYTES {
        let end = chunk_end(text);
        chunks.push(&text[..end]);
        text = &text[end..];
    }
    if !text.is_empty() {
        chunks.push(text);
    }
    chunks
}

fn chunk_end(text: &str) -> usize {
    let mut end = 0;
    let mut line_breaks = 0;
    let mut paragraph = None;
    let mut sentence = None;
    let mut punctuation = None;
    let mut whitespace = None;

    while end < MAX_BYTES {
        let rest = &text[end..];
        let ch = rest.chars().next().expect("text exceeds chunk size");
        let len = if rest.starts_with("\r\n") {
            2
        } else {
            token_len(rest).unwrap_or_else(|| ch.len_utf8())
        };
        if end + len > MAX_BYTES {
            break;
        }
        end += len;

        if ch == '\r' || ch == '\n' {
            line_breaks += 1;
        } else if !ch.is_whitespace() {
            line_breaks = 0;
        }

        // Only consider natural breaks near the limit so short paragraphs and
        // sentences don't create extra model calls.
        if end < MIN_NATURAL_BREAK {
            continue;
        }
        match ch {
            _ if line_breaks >= 2 => paragraph = Some(end),
            '.' | '!' | '?' | '。' | '！' | '？' | '؟' | '｡' | '…' => sentence = Some(end),
            ',' | ';' | ':' | '，' | '；' | '：' | '、' | '،' | '؛' => {
                punctuation = Some(end)
            }
            _ if ch.is_whitespace() => whitespace = Some(end),
            _ => {}
        }
    }

    paragraph
        .or(sentence)
        .or(punctuation)
        .or(whitespace)
        .unwrap_or(end)
}

fn token_len(text: &str) -> Option<usize> {
    let digits = text.strip_prefix("__PP_")?;
    // A placeholder is generated from a usize index.
    let count = digits
        .bytes()
        .take(usize::MAX.ilog10() as usize + 2)
        .take_while(u8::is_ascii_digit)
        .count();
    (count > 0 && digits.get(count..)?.starts_with("__")).then_some(5 + count + 2)
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn rejoins_long_multilingual_text_without_exceeding_the_byte_limit() {
        let text = "Test € 🌍。 Mixed punctuation, words، and emoji.\r\n\r\n".repeat(80);
        let chunks = split(&text);

        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|chunk| chunk.len() <= 1200));
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn preserves_a_short_input_verbatim() {
        assert!(split("").is_empty());
        assert_eq!(split("  text\r\n\t"), ["  text\r\n\t"]);
        let exactly_at_limit = "€".repeat(400);
        assert_eq!(split(&exactly_at_limit), [exactly_at_limit.as_str()]);
    }

    #[test]
    fn prefers_a_paragraph_break_over_later_sentence_and_space_breaks() {
        let paragraph = format!("{}\r\n  \r\n", "a".repeat(940));
        let text = format!("{paragraph}{}。 {}", "€".repeat(30), "b".repeat(300));
        let chunks = split(&text);

        assert_eq!(chunks[0], paragraph);
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn prefers_sentence_and_punctuation_breaks_over_later_spaces() {
        for mark in [".", "。", ",", "，", "؛"] {
            let prefix = format!("{}{mark}", "a".repeat(960));
            let text = format!("{prefix}{} {}", "b".repeat(100), "c".repeat(200));
            let chunks = split(&text);

            assert_eq!(chunks[0], prefix);
            assert_eq!(chunks.concat(), text);
        }
    }

    #[test]
    fn skips_early_breaks_and_uses_a_later_space() {
        let text = format!("Start.\n\n{} {}", "x".repeat(1110), "y".repeat(200));
        let chunks = split(&text);

        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].ends_with(' '));
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn splits_a_long_unbroken_run_at_valid_utf8_boundaries() {
        let text = "🐈🌏€".repeat(1201);
        let chunks = split(&text);

        assert!(chunks.iter().all(|chunk| chunk.len() <= 1200));
        assert!(
            chunks
                .iter()
                .take(chunks.len() - 1)
                .all(|chunk| chunk.len() >= 1197)
        );
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn moves_a_placeholder_past_the_limit_as_a_unit() {
        let before = "a".repeat(1196);
        let text = format!("{before}__PP_123__{}", "b".repeat(1200));
        let chunks = split(&text);

        assert_eq!(chunks[0], before);
        assert!(chunks[1].starts_with("__PP_123__"));
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn keeps_crlf_together_at_the_byte_limit() {
        let before = "x".repeat(1199);
        let text = format!("{before}\r\nnext");
        assert_eq!(split(&text), [before.as_str(), "\r\nnext"]);
    }
}
