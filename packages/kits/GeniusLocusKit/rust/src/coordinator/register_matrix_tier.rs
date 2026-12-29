//! `EstateCoordinator::register_matrix_tier`: Register a `MatrixTier` snapshot for `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - matrix tier (recall-scoring accelerator)

    /// Register a `MatrixTier` snapshot for `handle`. The `matrixAware` recall
    /// lane reads this registry; re-registering replaces the existing entry.
    /// When no tier is registered, all matrix score columns read 0.0 — correct
    /// for a fresh estate.
    pub fn register_matrix_tier(
        &mut self,
        handle: &EstateHandle,
        tier: crate::matrix::MatrixTier,
    ) {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.matrix_tiers.insert(*handle, Arc::new(tier));
    }
}
