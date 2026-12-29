// remove_at.rs: `Corpus::remove_at`, the remove body at a given instant.

use super::*;

impl Corpus {
    /// The body of `remove`, with `removed_sources.removed_at` taking `now_ms` (epoch
    /// milliseconds). `expunge` passes its caller's instant, so the expunge path reads no
    /// wall clock.
    pub(super) fn remove_at(&self, source_id: &str, now_ms: i64) -> CorpusKitResult<()> {
        let chunks = self.bundle_store.chunks_for_source(source_id, None)?;
        // Vector deletion fans out across every held provider's model_id so no
        // slot leaves orphan rows for a removed source. For N=1 this inner loop
        // runs once. model_ids are gathered once up front (stable for the corpus
        // lifetime) so the per-chunk loop does not re-borrow `slots`.
        let model_ids: Vec<&str> = self.slots.iter().map(|s| s.model_id.as_str()).collect();
        for chunk in &chunks {
            self.inverted_index.remove(&chunk.id.to_string())
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
            // Delete ALL vector_index rows for this chunk under EVERY held
            // model_id, not just the binary engram at vector_index=0: the float
            // lane stores a second row at vector_index=1 under the same
            // item_id. delete_all_vectors removes both and invalidates the float
            // index so a removed source cannot resurface through any signal's
            // dense float lane.
            for model_id in &model_ids {
                self.vector_store
                    .delete_all_vectors(&chunk.id.to_string(), model_id)
                    .map_err(|e| CorpusKitError::StoreUnavailable(format!("{:?}", e)))?;
            }
        }
        // Remove chunk entries from the reverse map so bm25_top_k_by_source
        // does not return stale source IDs for removed chunks.
        if let Ok(mut csm) = self.chunk_source_map.lock() {
            for chunk in &chunks {
                csm.remove(&chunk.id);
            }
        }
        // Record the source as removed so a subsequent reindex / BM25-rebuild /
        // first-ingest train (incl. the auto-triggered governor reindex) does NOT
        // re-embed it back into recall from the chunks table.
        self.removed_source_store.mark_removed(source_id, now_ms)?;
        Ok(())
    }
}
