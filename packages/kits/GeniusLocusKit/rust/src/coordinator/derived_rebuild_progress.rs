//! `EstateCoordinator::derived_rebuild_progress`: The running rebuild's latest progress report,
//! `None` when no rebuild span is open.

use super::*;

impl EstateCoordinator {
    /// The running rebuild's latest progress report, `None` when no rebuild
    /// span is open.
    pub fn derived_rebuild_progress(&self, handle: &EstateHandle) -> Option<RebuildProgress> {
        self.derived_rebuild_progress.borrow().get(handle).cloned()
    }
}
