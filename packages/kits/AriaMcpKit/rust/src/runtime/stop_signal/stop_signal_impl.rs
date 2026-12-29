//! `impl StopSignal`: the readers, and the open and close the runtime uses.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::StopSignal;

impl StopSignal {
    /// A new open signal. Nothing outside `crate::runtime` can close it, so a
    /// signal made here with no `StopSignalCloser` holding it never closes.
    pub(crate) fn open() -> Self {
        StopSignal { state: Arc::new((Mutex::new(false), Condvar::new())) }
    }

    /// True once the signal has closed.
    pub fn is_stopped(&self) -> bool {
        *self.stopped()
    }

    /// Block until the signal closes; returns at once when it already has.
    pub fn wait(&self) {
        let mut stopped = self.stopped();
        while !*stopped {
            stopped = self.state.1.wait(stopped).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Block until the signal closes or `timeout` passes. True when it has
    /// closed, false when the time ran out with it still open.
    pub fn wait_timeout(&self, timeout: Duration) -> bool {
        let (stopped, _) = self
            .state
            .1
            .wait_timeout_while(self.stopped(), timeout, |stopped| !*stopped)
            .unwrap_or_else(PoisonError::into_inner);
        *stopped
    }

    /// Close the signal and wake every waiter. Closing twice is the same as
    /// closing once.
    pub(in crate::runtime) fn close(&self) {
        *self.stopped() = true;
        self.state.1.notify_all();
    }

    /// The flag's guard. The flag is a plain `bool` no writer can leave half
    /// set, so a poisoned lock still holds a true value and is read through.
    fn stopped(&self) -> MutexGuard<'_, bool> {
        self.state.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
