use std::cell::Cell;

use super::*;

thread_local! {
    static BUSY_AT_READ: Cell<Option<bool>> = const { Cell::new(None) };
}

impl EstateCoordinator {
    /// Test seam: whether the foreground gate was busy at this thread's last kg-fact read, cleared by the call.
    pub fn take_foreground_busy_at_kg_fact_read() -> Option<bool> {
        BUSY_AT_READ.with(Cell::take)
    }

    pub(super) fn record_foreground_busy_at_kg_fact_read(&self) {
        BUSY_AT_READ.with(|busy| busy.set(Some(self.foreground_gate.is_busy())));
    }
}
