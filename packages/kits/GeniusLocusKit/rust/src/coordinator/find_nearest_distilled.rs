//! `EstateCoordinator::find_nearest_distilled`: Find the nearest distilled-tier vectors to `engram`
//! in the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - find_nearest_distilled

    /// Find the nearest distilled-tier vectors to `engram` in the estate
    /// addressed by `handle`.
    ///
    /// Thin wrapper over `VectorStore::find_nearest` scoped to the
    /// `"distillation-features-v1"` model lane. Called by the DistilledRecall
    /// recipe for no-inference Hamming NN on the distilled tier — the probe
    /// Engram is produced by `DistillationPipeline::query_fingerprint`, so no
    /// embedding model call is needed at search time.
    ///
    /// `limit = 0` returns an empty `Vec` without error (the inner
    /// `find_nearest` guards `k > 0` and returns early).
    ///
    /// Returns `VerbDispatchError::EstateNotOpen` for a stale handle;
    /// `VerbDispatchError::Verb(VerbError::NotSupportedByEstate)` when no
    /// VectorStore is registered for the estate.
    pub fn find_nearest_distilled(
        &self,
        handle: &EstateHandle,
        engram: &Engram,
        limit: usize,
    ) -> Result<Vec<VectorMatch>, VerbDispatchError> {
        // Validate that the handle is open before accessing the VectorStore.
        // Returns VerbDispatchError::EstateNotOpen for stale handles.
        self.estate_for_verb(handle)?;
        let store = self.vector_store_for(handle).ok_or_else(|| {
            // Estate is open but no VectorStore is registered. The distillation
            // tier requires a VectorStore; raise NotSupportedByEstate so callers
            // receive a typed, structured error.
            VerbDispatchError::Verb(VerbError::NotSupportedByEstate {
                verb: "findNearestDistilled".to_string(),
            })
        })?;
        // Dispatch to the distillation lane. model_id is the fixed string for
        // the structural fingerprint lane — "distillation-features-v1" — not
        // the estate's semantic embedding model. limit = 0 returns an empty
        // Vec without error (VectorStore::find_nearest guards k > 0 internally).
        // A CorpusKit-tombstoned drawer leaves the lane and the read widens to
        // fill `limit` (`LiveContentFilter`).
        self.live_content_filter(handle)
            .nearest(&store, engram, "distillation-features-v1", limit, synapsekit::engine::metric::DenseMetric::HAMMING)
            .map_err(|e| {
                VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: "findNearestDistilled".to_string(),
                    reason: e.to_string(),
                })
            })
    }
}
