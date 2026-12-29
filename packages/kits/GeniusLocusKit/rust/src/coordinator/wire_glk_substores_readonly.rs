//! `EstateCoordinator::wire_glk_substores_readonly`: Read-preserving v2 frozen startup: load the
//! persisted query tiers, without provider reconciliation, claim refresh, queue mounting, or
//! encoder-row seeding.

use super::*;

impl EstateCoordinator {
    /// Read-preserving v2 frozen startup: load the persisted query tiers,
    /// without provider reconciliation, claim refresh, queue mounting, or
    /// encoder-row seeding.
    pub fn wire_glk_substores_readonly(
        &mut self,
        handle: &EstateHandle,
        backing_storage: Arc<dyn Storage>,
        embedding_models: Vec<EmbeddingModelConfig>,
        now_millis: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.wire_substores_mode(handle, EstateKind::Glk, backing_storage, embedding_models, now_millis, false)
    }
}
