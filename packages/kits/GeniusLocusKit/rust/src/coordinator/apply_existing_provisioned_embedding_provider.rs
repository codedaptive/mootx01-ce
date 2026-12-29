//! `EstateCoordinator::apply_existing_provisioned_embedding_provider`:
//! `apply_provisioned_embedding_provider` for a frozen (read-preserving) open: activation reads the
//! recorded encoder_models row and never seeds one, so an estate with no active encoder recorded
//! keeps its lane off and is not mutated.

use super::*;

impl EstateCoordinator {
    /// `apply_provisioned_embedding_provider` for a frozen (read-preserving)
    /// open: activation reads the recorded encoder_models row and never seeds
    /// one, so an estate with no active encoder recorded keeps its lane off
    /// and is not mutated.
    pub fn apply_existing_provisioned_embedding_provider(&mut self, handle: &EstateHandle) {
        self.apply_provisioned_embedding_provider_with_seed(handle, false);
    }
}
