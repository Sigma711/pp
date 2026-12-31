pub(super) const DOWN: u32 = 10;
pub(super) const UP: u32 = 11;
pub(super) const FLAGS: u32 = 12;
pub(super) const FN: i64 = 0x3F;
const F5: i64 = 0x60;
const SECONDARY_FN: u64 = 1 << 23;
const MODIFIERS: u64 = (1 << 16) | (1 << 17) | (1 << 18) | (1 << 19) | (1 << 20) | (1 << 22);

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Decision {
    Forward,
    Consume,
    Toggle,
}

pub(super) struct Key {
    consumed: bool,
    fn_held: bool,
}

impl Key {
    pub(super) fn new(fn_held: bool) -> Self {
        Self {
            consumed: false,
            fn_held,
        }
    }

    pub(super) fn handle(
        &mut self,
        event: u32,
        key: i64,
        flags: u64,
        repeated: bool,
        physical_fn: impl FnOnce() -> bool,
    ) -> Decision {
        if event == FLAGS {
            if key == FN {
                self.fn_held = flags & SECONDARY_FN != 0;
            }
            return Decision::Forward;
        }
        if key != F5 {
            return Decision::Forward;
        }
        match event {
            UP if std::mem::take(&mut self.consumed) => Decision::Consume,
            DOWN if repeated && self.consumed => Decision::Consume,
            DOWN if !repeated => {
                // Quartz can label plain F5 with the Fn flag, so check physical Fn separately.
                // A missed Fn release must not suppress later plain F5 presses.
                self.fn_held &= flags & SECONDARY_FN != 0;
                self.consumed = !self.fn_held && flags & MODIFIERS == 0 && !physical_fn();
                if self.consumed {
                    Decision::Toggle
                } else {
                    Decision::Forward
                }
            }
            _ => Decision::Forward,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Decision::*, *};

    #[test]
    fn toggles_only_on_the_first_press_and_consumes_its_release() {
        let mut key = Key::new(false);
        assert_eq!(key.handle(DOWN, F5, 0, false, || false), Toggle);
        assert_eq!(key.handle(DOWN, F5, 0, true, || false), Consume);
        assert_eq!(key.handle(UP, F5, 0, false, || false), Consume);
        assert_eq!(key.handle(UP, F5, 0, false, || false), Forward);
        assert_eq!(key.handle(DOWN, 0x69, 0, false, || false), Forward);
    }

    #[test]
    fn forwards_modified_keys_and_their_repeats_and_releases() {
        let mut key = Key::new(false);
        assert_eq!(key.handle(DOWN, F5, 0, false, || true), Forward);
        for bit in [16, 17, 18, 19, 20, 22] {
            let flag = 1 << bit;
            assert_eq!(key.handle(DOWN, F5, flag, false, || false), Forward);
            assert_eq!(key.handle(DOWN, F5, flag, true, || false), Forward);
            assert_eq!(key.handle(UP, F5, flag, false, || false), Forward);
        }
    }

    #[test]
    fn distinguishes_physical_fn_from_the_quartz_flag() {
        let mut key = Key::new(false);
        assert_eq!(
            key.handle(FLAGS, FN, SECONDARY_FN, false, || false),
            Forward
        );
        assert_eq!(key.handle(DOWN, F5, SECONDARY_FN, false, || false), Forward);
        assert_eq!(key.handle(FLAGS, FN, 0, false, || false), Forward);
        assert_eq!(key.handle(DOWN, F5, SECONDARY_FN, false, || false), Toggle);
        assert_eq!(Key::new(true).handle(DOWN, F5, 0, false, || true), Forward);
    }

    #[test]
    fn recovers_from_a_missing_fn_release() {
        let mut key = Key::new(false);
        key.handle(FLAGS, FN, SECONDARY_FN, false, || true);
        assert_eq!(key.handle(DOWN, F5, 0, false, || false), Toggle);
    }
}
