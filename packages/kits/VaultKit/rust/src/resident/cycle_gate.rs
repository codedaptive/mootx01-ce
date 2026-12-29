//! `CycleGate`: admits one resident cycle at a time, queuing the rest FIFO.

use super::cycle_admission::CycleAdmission;
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// Serializes resident cycles. One cycle holds the gate at a
/// time; later callers queue and are admitted oldest first. A release hands
/// the gate straight to the oldest waiter, so no newcomer can overtake it.
///
/// A new gate is closed. `close` refuses new callers and wakes every queued
/// waiter with `None`, while an admission already held stays valid until it is
/// dropped.
pub struct CycleGate {
    state: Mutex<GateState>,
    changed: Condvar,
}

struct GateState {
    open: bool,
    /// A cycle holds the gate, or it has been handed to a waiter that has not
    /// woken yet.
    active: bool,
    next_ticket: u64,
    queue: VecDeque<u64>,
    /// The ticket the gate was handed to and that has not claimed it yet.
    handed_to: Option<u64>,
    /// Bumped by every `close`; a waiter queued in an earlier epoch was
    /// cancelled, even if the gate has been opened again since.
    epoch: u64,
}

impl CycleGate {
    pub fn new() -> Self {
        let state = GateState {
            open: false,
            active: false,
            next_ticket: 0,
            queue: VecDeque::new(),
            handed_to: None,
            epoch: 0,
        };
        Self { state: Mutex::new(state), changed: Condvar::new() }
    }

    /// Start admitting cycles.
    pub fn open(&self) {
        self.lock().open = true;
    }

    /// Stop admitting cycles and wake every queued waiter, which gets `None`.
    pub fn close(&self) {
        let mut state = self.lock();
        state.open = false;
        state.queue.clear();
        state.epoch = state.epoch.wrapping_add(1);
        self.changed.notify_all();
    }

    /// Admit one cycle: at once when the gate is idle, otherwise after every
    /// earlier waiter, blocking until then. `None` when the gate is closed, or
    /// closes before this caller is handed the gate.
    pub fn acquire(&self) -> Option<CycleAdmission<'_>> {
        let mut state = self.lock();
        if !state.open {
            return None;
        }
        if !state.active {
            state.active = true;
            return Some(CycleAdmission::new(self));
        }
        let ticket = state.next_ticket;
        let epoch = state.epoch;
        state.next_ticket = ticket.wrapping_add(1);
        state.queue.push_back(ticket);
        loop {
            if state.handed_to == Some(ticket) {
                state.handed_to = None;
                return Some(CycleAdmission::new(self));
            }
            if state.epoch != epoch {
                return None;
            }
            state = self.changed.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// The number of callers queued for the gate (test builds and the
    /// `test-seams` feature only).
    #[cfg(any(test, feature = "test-seams"))]
    pub fn waiting_count(&self) -> usize {
        self.lock().queue.len()
    }

    /// Hand the gate to the oldest waiter, or leave it idle.
    pub(super) fn release(&self) {
        let mut state = self.lock();
        match state.queue.pop_front() {
            Some(ticket) => {
                state.handed_to = Some(ticket);
                self.changed.notify_all();
            }
            None => state.active = false,
        }
    }

    fn lock(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for CycleGate {
    fn default() -> Self {
        Self::new()
    }
}
