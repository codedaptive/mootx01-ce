// persist_maintained_counts.rs: `Corpus::persist_maintained_counts`, persists every trainable slot's maintained counts.

use super::*;

impl Corpus {
    /// Persist every trainable slot's maintained counts + growth anchors to the
    /// counts table. Called at BATCH boundaries (end of ingest / ingest_batch /
    /// reindex), never per chunk. Keyed by the slot's serving (model_id,
    /// model_version) — the accumulator shares that key. `now_millis` is the
    /// caller's instant in epoch milliseconds (determinism).
    pub(super) fn persist_maintained_counts(&self, now_millis: i64) -> CorpusKitResult<()> {
        for slot in &self.slots {
            let guard = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("counts accumulator lock poisoned".into())
            })?;
            let Some(state) = guard.as_ref() else { continue };
            let model_version = Self::slot_model_version(slot)?;
            // Same layout decision as the other write paths — see
            // CorpusProviderCountsStore::persist_counts_into. This is the path
            // whose cost the batching exists to amortize: re-serializing the
            // whole counts blob per chunk is O(N*vocab) over an import, which
            // term rows remove.
            self.counts_store.persist_counts_into(
                state.accumulator.as_ref(),
                &slot.model_id,
                &model_version,
                state.document_count,
                state.accumulator.counts_vocabulary_size(),
                now_millis,
                &self.storage.row_store(),
                // Maintained-counts persist: never clears the sentinel.
                false,
            )?;
        }
        Ok(())
    }
}
