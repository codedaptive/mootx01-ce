//! `LoopbackConnGate`'s constructors, admission, release and depth.

use std::sync::{Arc, Mutex};

use super::loopback_conn_gate::LoopbackConnGate;

impl LoopbackConnGate {
    pub(crate) fn new(max_concurrent: usize) -> Arc<Self> {
        Arc::new(Self {
            max_concurrent,
            active: Mutex::new(0),
        })
    }

    /// Test-only constructor: returns an owned (non-Arc) gate for gate-unit
    /// tests that don't need shared ownership.
    #[doc(hidden)]
    pub fn new_for_test(max_concurrent: usize) -> Self {
        Self {
            max_concurrent,
            active: Mutex::new(0),
        }
    }

    /// Admission check (accept thread, NON-BLOCKING): test whether a new connection
    /// fits within the cap. Returns `true` and increments the active count if
    /// so (caller MUST call `release()` when done); returns `false` if the cap
    /// is already reached (caller should shed with HTTP 503 and close).
    ///
    /// This method NEVER blocks: it takes the lock, compares, and returns. `&self` is
    /// accepted so the method works with both `Arc<LoopbackConnGate>` (via
    /// Deref) and owned values in tests.
    pub fn try_enqueue(&self) -> bool {
        let mut count = self.active.lock().unwrap();
        if *count >= self.max_concurrent {
            return false;
        }
        *count += 1;
        true
    }

    /// Release an admitted connection. Decrements the active count, freeing
    /// the slot for the next `try_enqueue()`.
    pub fn release(&self) {
        let mut count = self.active.lock().unwrap();
        if *count > 0 {
            *count -= 1;
        }
    }

    /// Current active count. Informational; used by tests and gate accessor.
    pub fn current_depth(&self) -> usize {
        *self.active.lock().unwrap()
    }
}
