//! `PollWait`: what one pass of an interval wait does next.

use std::time::Duration;

/// One pass of the wait the watcher's poll loop and the estate-poll thread
/// run between polls, as `next_poll_wait` decides it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PollWait {
    /// The run stopped or another run replaced it: the wait returns false.
    Stop,
    /// The interval elapsed for the current run: the wait returns true.
    Elapsed,
    /// Sleep up to this long, or until woken, then decide again.
    Wait(Duration),
}
