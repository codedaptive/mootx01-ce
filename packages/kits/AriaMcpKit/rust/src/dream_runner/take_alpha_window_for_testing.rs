//! `take_alpha_window_for_testing`: the dream runner's REM-ALPHA window test
//! seam. Compiled only under the dev-only `test-seams` feature.
//!
//! The ALPHA arm of a `mootx01 dream` run records the recall-trace window
//! bounds on the calling thread before it opens the ALPHA reader, so a run the
//! queue gate skips records too. A test takes the slot after the run to read
//! the bounds.

use super::record_alpha_window::ALPHA_WINDOW;

/// Test seam: the `(since, now)` REM-ALPHA window this thread's dream runs
/// recorded since the last take, leaving the slot empty.
pub fn take_alpha_window_for_testing() -> Option<(String, String)> {
    ALPHA_WINDOW.with(|window| window.borrow_mut().take())
}
