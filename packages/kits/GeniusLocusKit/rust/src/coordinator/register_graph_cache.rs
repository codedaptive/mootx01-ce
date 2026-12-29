//! `EstateCoordinator::register_graph_cache`: Register a `GraphCache` for the given estate handle.

use super::*;

impl EstateCoordinator {
    // MARK: - graph cache + preference store (recall-scoring accelerators)

    /// Register a `GraphCache` for the given estate handle.
    ///
    /// The `matrixAware` recall lane reads this cache to populate the `graph`
    /// score column during the `unionBest` scoring pass. The cache must hold
    /// pre-built per-drawer graph centrality scores from the dreaming cycle; the
    /// recall path performs candidate-frontier lookups only and never triggers
    /// synchronous estate-wide graph traversal (spec §15).
    ///
    /// Re-registering replaces the existing entry. The `graph` column remains 0.0
    /// when no cache is registered — correct, not an error.
    pub fn register_graph_cache(
        &mut self,
        handle: &EstateHandle,
        cache: Arc<dyn crate::recall::GraphCache>,
    ) {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        self.graph_caches.insert(*handle, cache);
    }
}
