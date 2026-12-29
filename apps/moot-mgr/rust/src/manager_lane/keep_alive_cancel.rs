//! The cancel signal of one keep-alive loop: set by `stop` or by a `record_user_check` that replaces
//! the loop, and waited on by the production sleeper so a cancel ends a wait at once.

use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

/// One loop's cancel flag and the condition variable its waits sleep on.
#[derive(Default)]
pub struct KeepAliveCancel {
    cancelled: Mutex<bool>,
    wake: Condvar,
}

impl KeepAliveCancel {
    /// Whether the loop has been told to end.
    pub fn is_cancelled(&self) -> bool {
        *self.cancelled.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// End the loop and wake its wait.
    pub(super) fn cancel(&self) {
        *self.cancelled.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.wake.notify_all();
    }

    /// Wait up to `duration` unless cancelled first. True when the wait ran out uncancelled.
    pub(super) fn wait(&self, duration: Duration) -> bool {
        let cancelled = self.cancelled.lock().unwrap_or_else(PoisonError::into_inner);
        let (cancelled, _) = self
            .wake
            .wait_timeout_while(cancelled, duration, |cancelled| !*cancelled)
            .unwrap_or_else(PoisonError::into_inner);
        !*cancelled
    }
}
