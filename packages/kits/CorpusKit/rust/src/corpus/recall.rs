// recall.rs: `Corpus::recall`, hybrid recall over the corpus.

use super::*;

impl Corpus {
    /// Recall the top-k chunks relevant to a query.
    ///
    /// Embeds the query and fuses vector kNN hits + BM25 keyword hits
    /// via Reciprocal Rank Fusion (SPEC § 5, B-4). Both passes are
    /// filtered to the DEFAULT signal's model id. Per-signal fan-out is exposed
    /// additively via `float_nearest_per_signal`; this method
    /// is unchanged for existing callers.
    ///
    /// `_now_millis`: Reserved; included for API symmetry with `ingest`
    /// and determinism discipline.
    pub fn recall(
        &self,
        query: &str,
        limit: usize,
        _now_millis: i64,
    ) -> CorpusKitResult<Vec<ScoredChunk>> {
        let slot = self.default_slot();
        let probe = {
            let guard = slot
                .handle
                .lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))?;
            guard
                .provider()
                .embed(query)
                .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{:?}", e)))?
        };

        hybrid_recall(
            &probe,
            query,
            &slot.model_id,
            limit,
            &self.vector_store,
            &self.inverted_index,
            &self.bundle_store,
            HybridRecallConfiguration::default(),
        )
    }
}
