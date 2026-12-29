//! `EstateCoordinator::recall_generation`: the recall mutation generation of
//! one estate.

use super::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The recall mutation generation of `handle`: how many times a write
    /// verb, duty run, registration or retrain has bumped it since the estate
    /// opened, 0 before the first bump or for an estate not open.
    pub fn recall_generation(&self, handle: &EstateHandle) -> u64 {
        self.recall_generations.borrow().get(handle).copied().unwrap_or(0)
    }
}
