// standby_trace.rs: `StandbyTrace`, the drain workers' lease-standby polls a test waits on
// (test builds only).

use super::*;

/// Counts, per worker, the lease-standby polls it has made. A worker records a
/// poll after it found the lease held by a live peer and before it waits.
#[cfg(test)]
#[derive(Default)]
pub(super) struct StandbyTrace {
    /// `(encode worker polls, import worker polls)`.
    polls: std::sync::Mutex<(u64, u64)>,
    changed: std::sync::Condvar,
}

#[cfg(test)]
impl StandbyTrace {
    pub(super) fn record_encode(&self) {
        self.polls.lock().expect("standby trace").0 += 1;
        self.changed.notify_all();
    }

    pub(super) fn record_import(&self) {
        self.polls.lock().expect("standby trace").1 += 1;
        self.changed.notify_all();
    }

    /// Block until both workers have polled at least once, or `timeout` passes.
    /// Returns the counts last seen.
    pub(super) fn wait_for_both(&self, timeout: Duration) -> (u64, u64) {
        let deadline = std::time::Instant::now() + timeout;
        let mut polls = self.polls.lock().expect("standby trace");
        while polls.0 == 0 || polls.1 == 0 {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            polls = self.changed.wait_timeout(polls, remaining).expect("standby trace wait").0;
        }
        *polls
    }
}
