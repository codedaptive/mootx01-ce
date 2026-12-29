//! basis_retrain_ended.rs — marks the end of an estate's basis retrain.

use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    /// Mark the end of a basis retrain of `handle`, whatever its outcome:
    /// bump the recall generation, so a recall cached while the retrain
    /// published its basis never serves after it.
    pub fn basis_retrain_ended(&self, handle: &EstateHandle) {
        self.bump_recall_generation(handle);
    }
}
