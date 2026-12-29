use super::*;

impl Corpus {
    /// At open, after expunge and after composition pull, finish only the BM25
    /// and vector deletes still owed for covered chunks. Always evict those
    /// chunks from the in-memory reverse map. Readers independently gate coverage.
    pub fn reconcile_erasure_derived_state(&self) -> CorpusKitResult<()> {
        let (covered, bm25, vectors) = self.owed_erasure_cleanup()?;
        for spelling in bm25 {
            self.inverted_index.remove(&spelling)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        }
        for (spelling, model) in vectors {
            self.vector_store.delete_all_vectors(&spelling, &model)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        let mut csm = self.chunk_source_map.lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("chunk-source map lock poisoned".into()))?;
        for id in covered { csm.remove(&id); }
        Ok(())
    }
}
