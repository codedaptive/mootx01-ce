use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use super::gate_state::GateState;
use super::{ConcurrencyGate, FifoSlots};

impl ConcurrencyGate {
    pub fn new(max_concurrent: usize, max_queued: usize) -> Arc<Self> {
        Arc::new(Self {
            max_concurrent,
            max_queued,
            state: Mutex::new(GateState { admitted: 0 }),
            slots: FifoSlots::new(max_concurrent),
            liveness: OnceLock::new(),
        })
    }

    pub fn try_enqueue(self: &Arc<Self>) -> bool {
        let admitted = {
            let mut state = self.locked();
            let admitted = state.admitted < self.max_concurrent + self.max_queued;
            if admitted {
                state.admitted += 1;
            }
            admitted
        };
        if let Some(monitor) = self.liveness.get() {
            if admitted {
                monitor.gate_admitted();
            } else {
                monitor.gate_shed(self.max_concurrent, self.max_queued);
            }
        }
        admitted
    }

    pub fn wait_for_slot(&self) {
        self.slots.acquire();
    }

    pub fn release(&self) {
        {
            let mut state = self.locked();
            state.admitted = state.admitted.saturating_sub(1);
        }
        self.slots.release();
        if let Some(monitor) = self.liveness.get() {
            monitor.request_completed();
        }
    }

    pub fn current_depth(&self) -> usize {
        self.locked().admitted
    }

    pub fn try_acquire(self: &Arc<Self>) -> bool {
        if !self.try_enqueue() {
            return false;
        }
        self.wait_for_slot();
        true
    }

    fn locked(&self) -> MutexGuard<'_, GateState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
