//! `AdmissionGate`: a `StatsStore`'s lifecycle (`created` -> `opened` -> `closed`)
//! and the count of admitted calls that `close()` waits to drain.

use std::sync::{Condvar, Mutex, MutexGuard};

use super::admission::Admission;

/// Lifecycle states. In-memory only, never persisted. One field rather than separate
/// opened/closed flags, so no torn combination ("opened and closed") can exist.
#[derive(Default)]
enum Lifecycle {
    /// Constructed; `open()` has not succeeded yet. I/O is refused.
    #[default]
    Created,
    /// `open()` succeeded and `close()` has not run. I/O is admitted.
    Opened,
    /// `close()` ran. Terminal: I/O and `open()` are refused.
    Closed,
}

#[derive(Default)]
struct GateState {
    lifecycle: Lifecycle,
    /// Live `Admission`s: calls admitted and not yet finished.
    in_flight: usize,
}

/// Admits each store call by lifecycle state and counts the calls in flight.
///
/// The state and the count share one `Mutex`, so a call is either admitted before
/// `close()` marks the gate closed (and `close()` waits for it) or refused after.
/// The lock is held only to read or change them, never across a call's I/O.
/// `Mutex` and `Condvar` keep `StatsStore` `Send + Sync`.
#[derive(Default)]
pub(super) struct AdmissionGate {
    state: Mutex<GateState>,
    /// Signalled when the last admission is released after `close()` began.
    drained: Condvar,
}

impl AdmissionGate {
    /// Admit an I/O call: only while `opened`.
    pub(super) fn admit_io(&self) -> Option<Admission<'_>> {
        let state = self.lock();
        matches!(state.lifecycle, Lifecycle::Opened).then(|| self.admit(state))
    }

    /// Admit `open()`: in any state but `closed`.
    pub(super) fn admit_open(&self) -> Option<Admission<'_>> {
        let state = self.lock();
        (!matches!(state.lifecycle, Lifecycle::Closed)).then(|| self.admit(state))
    }

    /// `created` -> `opened`. An opened gate stays opened, and a closed one stays
    /// closed: a `close()` that ran during `open()` wins.
    pub(super) fn mark_opened(&self) {
        let mut state = self.lock();
        if matches!(state.lifecycle, Lifecycle::Created) {
            state.lifecycle = Lifecycle::Opened;
        }
    }

    /// Mark the gate `closed` from any state, then wait until every admitted call has
    /// finished. Idempotent; concurrent closes all wait.
    pub(super) fn close(&self) {
        let mut state = self.lock();
        state.lifecycle = Lifecycle::Closed;
        drop(self.drained.wait_while(state, |s| s.in_flight > 0).unwrap_or_else(|e| e.into_inner()));
    }

    /// Release one admission; the last release after `close()` began wakes the closers.
    pub(super) fn release(&self) {
        let mut state = self.lock();
        state.in_flight -= 1;
        if state.in_flight == 0 && matches!(state.lifecycle, Lifecycle::Closed) {
            self.drained.notify_all();
        }
    }

    fn admit(&self, mut state: MutexGuard<'_, GateState>) -> Admission<'_> {
        state.in_flight += 1;
        Admission::new(self)
    }

    /// The state lock. No code panics while holding it, but a poisoned lock is
    /// recovered rather than turned into a panic of every later call.
    fn lock(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
#[path = "admission_gate_tests.rs"]
mod tests;
