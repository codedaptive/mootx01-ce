//! `ConnectionPhaseLock`: what one served connection's two timers and its
//! serving path share.

use std::sync::{Mutex, PoisonError};

/// Where the serving path is with its connection; it marks each phase in
/// this order.
#[derive(PartialEq, Eq)]
enum Phase {
    Reading,
    Routing,
    Writing,
    Done,
}

/// The connection's phase, under one lock.
///
/// The serving path moves the phase on as it goes; each timer shuts the
/// socket down only in its own phase, holding the lock. So the read timer
/// never cuts an answer, and the write timer cuts only an answer still being
/// written, never a finished one.
pub(super) struct ConnectionPhaseLock {
    phase: Mutex<Phase>,
}

impl Default for ConnectionPhaseLock {
    fn default() -> Self {
        Self { phase: Mutex::new(Phase::Reading) }
    }
}

impl ConnectionPhaseLock {
    /// Records that the request read has returned; the read timer does nothing after this.
    pub(super) fn mark_read_done(&self) {
        self.set(Phase::Routing);
    }

    /// Records that the answer is being written; the write timer may act from here.
    pub(super) fn begin_writing(&self) {
        self.set(Phase::Writing);
    }

    /// Records that the answer's write has returned; the write timer does nothing after this.
    pub(super) fn mark_write_done(&self) {
        self.set(Phase::Done);
    }

    /// The read timer's action: runs `shut_down` while holding the lock, only
    /// while the request is still being read, and says whether it ran.
    pub(super) fn shut_down_if_reading(&self, shut_down: impl FnOnce()) -> bool {
        self.shut_down_if(Phase::Reading, shut_down)
    }

    /// The write timer's action: runs `shut_down` while holding the lock, only
    /// while the answer is still being written, and says whether it ran.
    pub(super) fn shut_down_if_writing(&self, shut_down: impl FnOnce()) -> bool {
        self.shut_down_if(Phase::Writing, shut_down)
    }

    fn set(&self, phase: Phase) {
        *self.phase.lock().unwrap_or_else(PoisonError::into_inner) = phase;
    }

    fn shut_down_if(&self, phase: Phase, shut_down: impl FnOnce()) -> bool {
        let current = self.phase.lock().unwrap_or_else(PoisonError::into_inner);
        if *current != phase {
            return false;
        }
        shut_down();
        true
    }
}

#[cfg(test)] #[path = "connection_phase_lock_tests.rs"] mod tests;
