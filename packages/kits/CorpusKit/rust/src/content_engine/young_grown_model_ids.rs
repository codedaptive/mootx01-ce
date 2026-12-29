// young_grown_model_ids.rs: which slots the young-basis settle owes a
// retrain: each trained trainable slot whose basis is young (trained on fewer
// chunks than the stable threshold) and whose indexed corpus has grown past
// what it was trained on. The settle asks before it tries the one-pass reindex
// gate and again once it holds it, because a pass that ran in between may have
// made a basis stable or caught it up, and only an explicit reindex retrains a
// stable basis. The settle retrains only the slots the second answer names.
//
// Tests: rust/tests/integration/settle_gate_recheck_tests.rs,
// settle_young_slots_only_tests.rs and passage_young_basis_settle_tests.rs.

use super::*;

impl CorpusContentEngine {
    /// The model ids, in slot order, of the trained trainable slots whose basis
    /// is young and whose indexed corpus counts more chunks than it was trained
    /// on. Empty when the settle owes nothing.
    pub(super) fn young_grown_model_ids(&self) -> CorpusKitResult<Vec<String>> {
        let stable_threshold = Self::PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD;
        let mut cached_indexed_count: Option<usize> = None;
        let mut selected = Vec::new();

        for slot in &self.slots {
            if slot.fresh_basis_blob.is_none() {
                continue;
            }
            let digest = slot
                .basis_digest
                .lock()
                .map_err(|_| {
                    CorpusKitError::StoreUnavailable("basis digest mutex poisoned".into())
                })?
                .clone();
            // An untrained slot is first-ingest territory, not settle territory.
            if digest.is_empty() {
                continue;
            }
            let model_id = slot.model_id.clone();
            let model_version = slot
                .handle
                .lock()
                .map_err(|_| {
                    CorpusKitError::StoreUnavailable("provider handle mutex poisoned".into())
                })?
                .provider()
                .model_version()
                .to_string();
            // Metadata-only read: the settle check runs after every drained
            // batch and must not load the basis payload.
            let Some(trained) = self.basis_store.trained_chunk_count(&model_id, &model_version)?
            else {
                continue;
            };
            if trained >= stable_threshold {
                continue; // Stable basis: explicit reindex only.
            }
            // Young basis: ANY growth of the INDEXED corpus retrains.
            let indexed_count = match cached_indexed_count {
                Some(count) => count,
                None => *cached_indexed_count
                    .insert(self.index_state.count_excluding(FEED_CURSOR_ROW_ID)?),
            };
            if indexed_count > trained {
                selected.push(model_id);
            }
        }
        Ok(selected)
    }
}
