//! One local model worker, with independent cancellation for each result window.
use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub(super) struct Job {
    pub id: u64,
    pub text: String,
    pub language: &'static str,
    pub context: bool,
    pub source: String,
    pub notes: Option<Notes>,
}

// Yield to other cards after each short group, even for very long entries.
pub(super) struct Notes {
    pub output: Option<String>,
    pub translated: String,
    pending: VecDeque<String>,
    offset: usize,
}

impl Notes {
    pub fn new(entry: String, output: Option<String>) -> Self {
        Self {
            output,
            translated: String::new(),
            pending: entry.lines().map(str::to_owned).collect(),
            offset: 0,
        }
    }
    pub fn next_batch(&mut self) -> (String, usize) {
        let start = self.offset;
        let count = self.pending.len().min(4);
        self.offset += count;
        (
            self.pending.drain(..count).collect::<Vec<_>>().join("\n"),
            start,
        )
    }
    pub fn append(&mut self, section: &str) {
        if !self.translated.is_empty() {
            self.translated.push('\n');
        }
        self.translated.push_str(section);
    }
    pub fn has_more(&self) -> bool {
        !self.pending.is_empty()
    }
}

#[derive(Default)]
pub(super) struct Queue {
    sequence: u64,
    pending: VecDeque<Job>,
    definitions: VecDeque<Job>,
    running: Option<(u64, Arc<AtomicBool>)>,
}

impl Queue {
    pub fn push(
        &mut self,
        text: String,
        language: &'static str,
        context: bool,
        source: String,
    ) -> u64 {
        self.sequence += 1;
        self.pending.push_back(Job {
            id: self.sequence,
            text,
            language,
            context,
            source,
            notes: None,
        });
        self.sequence
    }

    pub fn notes(&mut self, mut job: Job, notes: Notes) {
        job.notes = Some(notes);
        self.definitions.push_back(job);
    }

    pub fn start(&mut self) -> Option<(Job, Arc<AtomicBool>)> {
        if self.running.is_some() {
            return None;
        }
        let job = self
            .pending
            .pop_front()
            .or_else(|| self.definitions.pop_front())?;
        let cancelled = Arc::new(AtomicBool::new(false));
        self.running = Some((job.id, cancelled.clone()));
        Some((job, cancelled))
    }

    pub fn accepts(&self, id: u64) -> bool {
        self.running
            .as_ref()
            .is_some_and(|(active, flag)| *active == id && !flag.load(Ordering::Relaxed))
    }

    pub fn complete(&mut self, id: u64) -> bool {
        if self
            .running
            .as_ref()
            .is_none_or(|(active, _)| *active != id)
        {
            return false;
        }
        self.running
            .take()
            .is_some_and(|(_, flag)| !flag.load(Ordering::Relaxed))
    }

    pub fn dismiss(&mut self, id: u64) {
        self.pending.retain(|job| job.id != id);
        self.definitions.retain(|job| job.id != id);
        if let Some((active, flag)) = &self.running
            && *active == id
        {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.definitions.clear();
        if let Some((_, flag)) = &self.running {
            flag.store(true, Ordering::Relaxed);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closing_a_queued_card_skips_it_and_keeps_the_running_card() {
        let mut queue = Queue::default();
        let first = queue.push("First".into(), "English", true, String::new());
        let (running, token) = queue.start().unwrap();
        assert_eq!(running.id, first);
        let next = queue.push("Second".into(), "French", false, String::new());
        queue.dismiss(next);
        assert!(!token.load(Ordering::Relaxed));
        assert!(queue.complete(first));
        assert!(queue.start().is_none());
    }

    #[test]
    fn close_all_discards_queued_work_and_late_results() {
        let mut queue = Queue::default();
        let id = queue.push("First".into(), "English", false, String::new());
        let (_, token) = queue.start().unwrap();
        queue.push("Second".into(), "English", false, String::new());
        queue.clear();
        assert!(token.load(Ordering::Relaxed));
        assert!(!queue.complete(id));
        assert!(queue.start().is_none());
    }
}

#[cfg(test)]
#[test]
fn dismissed_cards_reject_late_translated_definitions() {
    let mut queue = Queue::default();
    let id = queue.push("apple".into(), "Chinese", true, "en".into());
    let _ = queue.start().unwrap();
    assert!(queue.accepts(id));
    queue.dismiss(id);
    assert!(!queue.accepts(id));
    assert!(!queue.complete(id));
}

#[cfg(test)]
#[test]
fn primary_translations_precede_the_next_batch_of_a_pinned_dictionary_entry() {
    let mut queue = Queue::default();
    let first = queue.push("run".into(), "Chinese", true, "en".into());
    let (job, _) = queue.start().unwrap();
    assert!(queue.complete(first));
    queue.notes(job, Notes::new("v. move quickly".into(), Some("跑".into())));
    let second = queue.push("apple".into(), "Chinese", true, "en".into());
    assert_eq!(queue.start().unwrap().0.id, second);
    queue.dismiss(first);
    assert!(queue.complete(second));
    assert!(queue.start().is_none());
}
