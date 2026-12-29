//! `record_dream_step`: the per-thread log behind the dream runner's step
//! test seam. Compiled only under the dev-only `test-seams` feature.
//!
//! Each step of a `mootx01 dream` run records its stage label here as it
//! starts, so a test can pin the run's order; `take_dream_steps_for_testing`
//! reads and empties the log.

use std::cell::RefCell;

thread_local! {
    pub(super) static DREAM_STEPS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// Append `step` to this thread's dream step log.
pub(super) fn record_dream_step(step: &'static str) {
    DREAM_STEPS.with(|steps| steps.borrow_mut().push(step));
}
