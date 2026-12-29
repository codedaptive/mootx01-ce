//! `FloatBruteForceIndex::search_farthest`: the anti-similarity search.

use super::*;

impl FloatBruteForceIndex {
    /// k-FARTHEST neighbours by a float metric — the most DISSIMILAR
    /// vectors first (anti-similarity retrieval).
    ///
    /// Reuses the linear scan and requested metric of `search`, sorting distance
    /// descending rather than ascending. Both directions treat unordered float
    /// comparisons as equal and break ties by `vec_hash` ascending, then by
    /// `(item_id, vector_index, model_id, model_version)` ascending.
    ///
    /// Errors are the same `InvalidPayload` cases as `search`.
    pub fn search_farthest(
        &self,
        probe: &VectorPayload,
        metric: DenseMetric,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Result<Vec<DenseHit>, SynapseKitError> {
        self.search_directed(probe, metric, k, filter, SearchDirection::Farthest)
    }
}
