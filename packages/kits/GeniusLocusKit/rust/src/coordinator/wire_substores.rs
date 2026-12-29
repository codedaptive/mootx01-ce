//! `EstateCoordinator::wire_substores`: Wire the sub-stores an open estate's kind calls for.

use super::*;

impl EstateCoordinator {
    /// Wire the sub-stores an open estate's kind calls for. `Glk` and
    /// `CorpusOnly` get the ATTACHED-mode `CorpusContentEngine` (BM25 +
    /// internal vectors, Drawer-ID keyed) over the LocusKit-backed adapter,
    /// the on_encoded drain-stage rider, and the engine's ingest queue; `Glk`
    /// also borrows the engine's shared dense `VectorStore` for the
    /// scored-recall lane and applies the GLK composite schema. `LocusOnly`
    /// wires nothing. Registering over an already-wired estate replaces the
    /// entries.
    ///
    /// `now_millis` stamps the provider reconciliation; the engine interior
    /// never reads the clock.
    pub fn wire_substores(
        &mut self,
        handle: &EstateHandle,
        kind: EstateKind,
        backing_storage: Arc<dyn Storage>,
        embedding_models: Vec<EmbeddingModelConfig>,
        now_millis: i64,
    ) -> Result<(), GeniusLocusKitError> {
        self.wire_substores_mode(handle, kind, backing_storage, embedding_models, now_millis, true)
    }
}
