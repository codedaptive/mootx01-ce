//! `EstateCoordinator::record_rebuild_progress`: Record a rebuild progress report and hand it to
//! the estate's host observer, if one is registered.

use super::*;

impl EstateCoordinator {
    /// Record a rebuild progress report and hand it to the estate's host
    /// observer, if one is registered. Called by the retrain's progress
    /// callback, once per batch.
    pub fn record_rebuild_progress(&self, handle: &EstateHandle, progress: RebuildProgress) {
        self.derived_rebuild_progress.borrow_mut().insert(*handle, progress.clone());
        let observer = self.rebuild_progress_observers.borrow().get(handle).cloned();
        if let Some(observer) = observer {
            observer(&progress);
        }
    }
}
