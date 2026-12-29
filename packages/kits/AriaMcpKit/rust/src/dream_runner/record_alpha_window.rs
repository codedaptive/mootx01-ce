//! `record_alpha_window`: the per-thread slot behind the dream runner's
//! REM-ALPHA window test seam. Compiled only under the dev-only `test-seams`
//! feature.
//!
//! The ALPHA arm of a `mootx01 dream` run records the recall-trace window
//! bounds it computed here, before it opens the ALPHA reader;
//! `take_alpha_window_for_testing` reads and empties the slot.

use std::cell::RefCell;

thread_local! {
    pub(super) static ALPHA_WINDOW: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// Store `(since, now)` as this thread's REM-ALPHA window, replacing any earlier one.
pub(super) fn record_alpha_window(since: &str, now: &str) {
    ALPHA_WINDOW.with(|window| *window.borrow_mut() = Some((since.to_owned(), now.to_owned())));
}
