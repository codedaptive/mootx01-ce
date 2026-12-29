//! `ManagerLaneAdmission`: the listener's admission count, the connections
//! being served, up to a limit.

use std::sync::{Mutex, PoisonError};

/// Counts the connections being served, up to a limit.
pub(super) struct ManagerLaneAdmission {
    limit: usize,
    in_flight: Mutex<usize>,
}

impl ManagerLaneAdmission {
    pub(super) fn new(limit: usize) -> Self {
        Self { limit, in_flight: Mutex::new(0) }
    }

    /// Takes a slot and returns true, or returns false when all `limit` are taken.
    pub(super) fn admit(&self) -> bool {
        let mut count = self.in_flight.lock().unwrap_or_else(PoisonError::into_inner);
        if *count >= self.limit {
            return false;
        }
        *count += 1;
        true
    }

    /// Frees a slot taken by `admit()`.
    pub(super) fn release(&self) {
        let mut count = self.in_flight.lock().unwrap_or_else(PoisonError::into_inner);
        *count = count.saturating_sub(1);
    }
}

#[cfg(test)] #[path = "manager_lane_admission_tests.rs"] mod tests;
