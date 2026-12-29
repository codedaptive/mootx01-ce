//! `EstateCoordinator::matrix_tier`: The `MatrixTier` registered for `handle`, if any.

use super::*;

impl EstateCoordinator {
    /// The `MatrixTier` registered for `handle`, if any. The `matrixAware`
    /// recall path reads this to populate co-occurrence / field-fit / temporal score columns.
    pub fn matrix_tier(&self, handle: &EstateHandle) -> Option<Arc<crate::matrix::MatrixTier>> {
        self.matrix_refresh_workers.get(handle).and_then(|worker| worker.current())
            .or_else(|| self.matrix_tiers.get(handle).cloned())
    }
}
