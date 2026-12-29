//! `deadline_remaining`: how much of a lane connection's request deadline is
//! left.

use std::time::Duration;

/// A request must arrive whole, headers and body, within 15 seconds of the
/// accept, so a client trickling bytes under the read timeout still cannot
/// hold a slot.
const REQUEST_DEADLINE: Duration = Duration::from_secs(15);

/// The request deadline less `elapsed` since the accept; zero once it has
/// passed.
pub(crate) fn deadline_remaining(elapsed: Duration) -> Duration {
    REQUEST_DEADLINE.saturating_sub(elapsed)
}

#[cfg(test)] #[path = "deadline_remaining_tests.rs"] mod tests;
