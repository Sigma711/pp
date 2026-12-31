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
    pub definition: String,
}

#[derive(Default)]
pub(super) struct Queue {
    sequence: u64,
    pending: VecDeque<Job>,
    running: Option<(u64, Arc<AtomicBool>)>,
}

impl Queue {
    pub fn push(
        &mut self,
        text: String,
        language: &'static str,
        context: bool,
        definition: String,
    ) -> u64 {
        self.sequence += 1;
        self.pending.push_back(Job {
            id: self.sequence,
            text,
            language,
            context,
            definition,
        });
        self.sequence
    }

    pub fn start(&mut self) -> Option<(Job, Arc<AtomicBool>)> {
        if self.running.is_some() {
            return None;
        }
        let job = self.pending.pop_front()?;
        let cancelled = Arc::new(AtomicBool::new(false));
        self.running = Some((job.id, cancelled.clone()));
        Some((job, cancelled))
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
        if let Some((active, flag)) = &self.running
            && *active == id
        {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn clear(&mut self) {
        self.pending.clear();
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
