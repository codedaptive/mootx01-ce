//! `EstateCoordinator::wire_glk_substores`: Wire a served estate as a full GLK composition:
//! `wire_substores` with `EstateKind::Glk`.

use super::*;

impl EstateCoordinator {
    /// Wire a served estate as a full GLK composition: `wire_substores` with
    /// `EstateKind::Glk`. The host entry points open a durable SQLite estate
    /// and want the complete semantic layer without naming `EstateKind`.
    pub fn wire_glk_substores(
        &mut self,
        handle: &EstateHandle,
        backing_storage: Arc<dyn Storage>,
        embedding_models: Vec<EmbeddingModelConfig>,
        now_millis: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.wire_substores_mode(handle, EstateKind::Glk, backing_storage, embedding_models, now_millis, true)
    }
}
