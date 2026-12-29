//! `EstateCoordinator::owed_count_calls`: Number of drawer-status counts run for the owed count
//! (tests only).

use super::*;

impl EstateCoordinator {
    /// Number of drawer-status counts run for the owed count (tests only).
    #[doc(hidden)]
    pub fn owed_count_calls(&self) -> usize {
        self.owed_count_calls.get()
    }
}
