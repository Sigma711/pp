//! Main-thread dictation preview. Speech callbacks contain full replacement text.
#[derive(PartialEq)]
enum Phase {
    Idle,
    Scheduled,
    Translating,
    Finishing,
}

pub(super) struct Live {
    source: String,
    translation: Option<String>,
    translated_source: String,
    phase: Phase,
}

impl Live {
    pub(super) fn new(translated: bool) -> Self {
        Self {
            source: String::new(),
            translation: translated.then(String::new),
            translated_source: String::new(),
            phase: Phase::Idle,
        }
    }
    pub(super) fn source(&self) -> &str {
        &self.source
    }
    pub(super) fn translation(&self) -> Option<&str> {
        self.translation.as_deref()
    }

    pub(super) fn exact_translation(&self) -> Option<&str> {
        self.translation()
            .filter(|t| !t.is_empty() && self.source == self.translated_source)
    }

    pub(super) fn revise(&mut self, text: String) {
        if !text.starts_with(&self.translated_source) {
            self.translated_source.clear();
            if let Some(note) = self.translation.as_mut() {
                note.clear();
            }
        }
        self.source = text;
    }

    pub(super) fn finishing(&self) -> bool {
        self.phase == Phase::Finishing
    }

    pub(super) fn finish(&mut self) -> bool {
        if self.finishing() {
            return false;
        }
        self.phase = Phase::Finishing;
        true
    }

    pub(super) fn schedule(&mut self) -> bool {
        if self.phase != Phase::Idle
            || self.translation.is_none()
            || self.source == self.translated_source
        {
            return false;
        }
        self.phase = Phase::Scheduled;
        true
    }

    pub(super) fn begin_preview(&mut self) -> Option<String> {
        if self.phase != Phase::Scheduled {
            return None;
        }
        if self.source == self.translated_source {
            self.phase = Phase::Idle;
            return None;
        }
        self.phase = Phase::Translating;
        Some(self.source.clone())
    }

    // A speaker can continue a sentence faster than the model can translate it.
    // Keep a still-valid prefix visible while the next snapshot is being translated.
    pub(super) fn receive(&mut self, input: String, result: Option<String>) -> bool {
        if self.phase != Phase::Translating {
            return false;
        }
        self.phase = Phase::Idle;
        let changed = self.source != input;
        if self.source.starts_with(&input) && result.is_some() {
            self.translated_source = input;
            self.translation = result;
        }
        changed
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revised_speech_replaces_the_draft_without_appending_it() {
        let mut live = Live::new(false);
        live.revise("meet at four".into());
        live.revise("meet at five".into());
        assert_eq!(live.source(), "meet at five");
        assert_eq!(live.translation(), None);
        assert!(!live.schedule());
    }

    #[test]
    fn previews_coalesce_while_speaking_and_reject_replaced_words() {
        let mut live = Live::new(true);
        live.revise("coffee".into());
        assert!(live.schedule());
        live.revise("coffee please".into());
        assert!(!live.schedule());
        let first = live.begin_preview().unwrap();
        assert_eq!(first, "coffee please");
        live.revise("tea please".into());
        assert!(!live.schedule());
        live.receive(first, Some("请给我咖啡".into()));
        assert_eq!(live.translation(), Some(""));
        assert!(live.schedule());
        let latest = live.begin_preview().unwrap();
        live.revise("tea please and cake".into());
        live.receive(latest, Some("请给我茶".into()));
        assert_eq!(live.translation(), Some("请给我茶"));
        live.revise("water please".into());
        assert_eq!(live.translation(), Some(""));
    }
    #[test]
    fn finish_is_once_only_and_does_not_commit_a_partial_translation() {
        let mut live = Live::new(true);
        live.revise("the draft".into());
        assert!(live.schedule());
        let draft = live.begin_preview().unwrap();
        assert!(live.finish());
        assert!(!live.finish());
        live.receive(draft, Some("草稿".into()));
        assert_eq!(live.translation(), Some(""));
        assert!(!live.schedule());
        assert!(live.finishing());
    }
    #[test]
    fn only_an_exact_final_transcript_can_reuse_its_translation() {
        let mut live = Live::new(true);
        live.revise("yes".into());
        assert!(live.schedule());
        let input = live.begin_preview().unwrap();
        live.receive(input, Some("是".into()));
        assert_eq!(live.exact_translation(), Some("是"));
        live.revise("yesterday".into());
        assert_eq!(live.exact_translation(), None);
    }
}
