use std::io;
use std::time::{Duration, Instant};

/// Return the strictly positive time left in the request's original budget.
pub(super) fn remaining_timeout(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|remaining| !remaining.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "daemon request deadline elapsed"))
}
