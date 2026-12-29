//! `EstateCoordinator::anomaly_sweep_room_listings`: Room container listings the anomaly sweep's
//! owed read has made, a test seam: the per-batch debt read must make none.

use super::*;

impl EstateCoordinator {
    /// Room container listings the anomaly sweep's owed read has made, a test seam: the per-batch
    /// debt read must make none.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn anomaly_sweep_room_listings(&self) -> usize { self.anomaly_sweep_room_listings.get() }
}
