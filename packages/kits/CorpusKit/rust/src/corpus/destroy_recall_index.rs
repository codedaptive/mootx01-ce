// destroy_recall_index.rs: `Corpus::destroy_recall_index`, drops the recall index.

use super::*;

impl Corpus {
    /// Destroy the recall index — clear BM25, chunk_source_map, and this
    /// corpus's own vector rows (ownership-scoped: its chunk IDs under its
    /// held models — never rows other lanes wrote to shared storage).
    ///
    /// Called by `EstateCoordinator::destroy` as part of the coordinated estate
    /// teardown path. After this call the corpus has no recall capability: BM25
    /// scores zero for all queries and the vector lane returns no results.
    ///
    /// BundleStore rows (chunks) are NOT deleted — BundleStore is append-only per
    /// PersistenceKit schema invariant. The verbatim content survives for audit;
    /// the recall capability is destroyed.
    pub fn destroy_recall_index(&self) -> CorpusKitResult<()> {
        // Step 1: Clear the durable InvertedIndexStore in one call — no per-chunk
        // iteration needed.
        self.inverted_index.clear_all()
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;

        if let Ok(mut csm) = self.chunk_source_map.lock() {
            csm.clear();
        }

        // Step 3: Delete this corpus's vector rows. Ownership-scoped: the corpus owns
        // exactly the rows keyed by its own chunk IDs under its held models' model_ids. On
        // shared storage the vectors table can also hold rows written by other lanes, and
        // destroying the corpus's recall index must never delete those. The chunk inventory
        // comes from the append-only chunks table, so it covers every chunk this corpus ever
        // wrote vectors for (already-removed sources' deletes are no-ops). Whole-table
        // teardown (`destroy_all_vectors`) is reserved for the whole-estate destruction path
        // in EstateCoordinator::destroy.
        let held_model_ids: Vec<String> =
            self.slots.iter().map(|s| s.model_id.clone()).collect();
        let source_ids = self.bundle_store.all_source_ids(None)?;
        for source_id in &source_ids {
            let chunks = self.bundle_store.chunks_for_source(source_id, None)?;
            for chunk in &chunks {
                for model_id in &held_model_ids {
                    self.vector_store
                        .delete_all_vectors(&chunk.id.to_string(), model_id)
                        .map_err(|e| CorpusKitError::StoreUnavailable(format!(
                            "destroy_recall_index vector teardown failed: {:?}", e)))?;
                }
            }
        }

        // Step 4: Wipe the persisted trained basis. A
        // destroyed corpus must leave no orphaned basis row: the next open would
        // otherwise reconstruct a trained provider whose basis no longer matches
        // any stored vectors. The basis table is not append-only, so deletion is
        // permitted.
        self.basis_store.delete_all()?;
        self.counts_store.delete_all()?;
        self.removed_source_store.delete_all()?;

        Ok(())
    }
}
