//! `EstateCoordinator::open_estate_count`: Number of estates currently open.

use super::*;

impl EstateCoordinator {
    /// Number of estates currently open.
    pub fn open_estate_count(&self) -> usize {
        self.registry.len()
    }
}
