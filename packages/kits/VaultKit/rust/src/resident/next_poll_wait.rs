//! `next_poll_wait`: one pass of an interval wait, decided without a clock.

use std::time::Duration;

use super::poll_wait::PollWait;

/// The next step of a wait for `interval`, `elapsed` into it, for a run that
/// is `still_current`.
///
/// `elapsed` is `None` when the interval is too long to add to the instant the
/// wait began: that wait has no deadline, so it sleeps in steps of `interval`
/// and never elapses. The callers read the clock and pass what they read.
pub(super) fn next_poll_wait(interval: Duration, elapsed: Option<Duration>, still_current: bool) -> PollWait {
    if !still_current {
        return PollWait::Stop;
    }
    let remaining = elapsed.map_or(interval, |elapsed| interval.saturating_sub(elapsed));
    if remaining.is_zero() {
        PollWait::Elapsed
    } else {
        PollWait::Wait(remaining)
    }
}
