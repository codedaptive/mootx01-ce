// CompletionClock: the twin of Swift's internal `HLCBox`.

use std::sync::{Mutex, PoisonError};

use substrate_types::hlc::HLCGenerator;

use crate::error::QueueError;
use crate::job::HLC;

/// A backend's completion clock: one HLC generator per backend, so every
/// completion stamp comes from one monotonic sequence (SubstrateTypes SPEC
/// I-28). A refused stamp leaves the generator's state unchanged (R-295).
pub(crate) struct CompletionClock(Mutex<HLCGenerator>);

impl CompletionClock {
    pub(crate) fn new(generator: HLCGenerator) -> Self {
        Self(Mutex::new(generator))
    }

    /// The next completion stamp at wall-clock `now_ms`.
    pub(crate) fn next(&self, now_ms: i64) -> Result<HLC, QueueError> {
        // A poisoned lock still holds a valid generator: send changes no state
        // on Err and cannot panic part-way.
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(now_ms)
            // send refuses only with CounterExhausted (R-295).
            .map_err(|_| QueueError::CounterExhausted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_carries_counter_into_next_millisecond() {
        let clock = CompletionClock::new(HLCGenerator::with_state(7, 4_102_444_800_000, i32::MAX));
        let stamp = clock.next(1_000).expect("a stamp below the top of range carries");
        assert_eq!(stamp, HLC::new(4_102_444_800_001, 0, 7));
    }

    #[test]
    fn next_refuses_exhausted_counter_and_keeps_state() {
        let clock = CompletionClock::new(HLCGenerator::with_state(7, i64::MAX, i32::MAX));
        assert!(matches!(clock.next(1_000), Err(QueueError::CounterExhausted)));
        assert!(matches!(clock.next(1_000), Err(QueueError::CounterExhausted)));
        let state = clock.0.lock().expect("lock is not poisoned").current_time();
        assert_eq!(state, HLC::new(i64::MAX, i32::MAX, 7));
    }
}
