//! `take_dream_steps_for_testing`: the dream runner's step test seam.
//! Compiled only under the dev-only `test-seams` feature.
//!
//! `run_one_dreaming_cycle_with_after_open` and the batches it pays record each step's
//! stage label on the calling thread as the step starts. A test takes the log
//! before a run to empty it, and after the run to read the steps in order.

use super::record_dream_step::DREAM_STEPS;

/// Test seam: the stage labels this thread's dream runs recorded since the
/// last take, in the order the steps started, leaving the log empty.
pub fn take_dream_steps_for_testing() -> Vec<&'static str> {
    DREAM_STEPS.with(|steps| std::mem::take(&mut *steps.borrow_mut()))
}
