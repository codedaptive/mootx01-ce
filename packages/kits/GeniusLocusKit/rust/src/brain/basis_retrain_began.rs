//! basis_retrain_began.rs — marks the start of an estate's basis retrain.

use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// Mark the start of a basis retrain of `handle`: bump the recall
    /// generation (a cached recall never outlives the retrain's write) and
    /// keep the duty census cursor as it stands now, so
    /// `record_retrain_outcome` can tell whether a census fold ran while the
    /// retrain worked. `reindex_corpus` calls it; a host that runs the retrain
    /// outside `reindex_corpus` calls it before the retrain, then
    /// `record_retrain_outcome` and `basis_retrain_ended` after it.
    pub fn basis_retrain_began(&self, handle: &EstateHandle) {
        self.bump_recall_generation(handle);
        let cursor = self.duty_census.borrow().get(handle).and_then(|census| census.cursor);
        self.retrain_entry_census_cursors.borrow_mut().insert(*handle, cursor);
    }
}
