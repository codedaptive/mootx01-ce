//! `SharedState`: the resident service's state under one lock, shared with its
//! estate-poll thread.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::estate_poll_wait::estate_poll_wait;
use super::poll_wait::PollWait;
use super::service_state::ServiceState;

/// The service state under one lock, and the signal that wakes the
/// estate-poll thread on `stop`.
pub(super) struct SharedState {
    state: Mutex<ServiceState>,
    estate_poll_wake: Condvar,
}

impl SharedState {
    pub(super) fn new() -> Self {
        Self { state: Mutex::new(ServiceState::default()), estate_poll_wake: Condvar::new() }
    }

    /// The state, also after a thread panicked while holding it.
    pub(super) fn lock(&self) -> MutexGuard<'_, ServiceState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Wake the estate-poll thread so it sees a stop.
    pub(super) fn wake_estate_poll(&self) {
        self.estate_poll_wake.notify_all();
    }

    /// Wait one estate-poll interval: true when it elapsed while the run
    /// `token` still runs, false as soon as the service stops or another run
    /// replaces it.
    pub(super) fn wait_for_estate_poll(&self, interval: Duration, token: u64) -> bool {
        let start = Instant::now();
        // An interval too long to add to now has no deadline: it waits in
        // steps of itself and never elapses.
        let bounded = start.checked_add(interval).is_some();
        let mut state = self.lock();
        loop {
            match estate_poll_wait(&state, token, interval, bounded.then(|| start.elapsed())) {
                PollWait::Stop => return false,
                PollWait::Elapsed => return true,
                PollWait::Wait(remaining) => {
                    state = self
                        .estate_poll_wake
                        .wait_timeout(state, remaining)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0;
                }
            }
        }
    }
}
