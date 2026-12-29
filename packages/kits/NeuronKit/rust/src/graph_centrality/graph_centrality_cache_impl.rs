// graph_centrality/graph_centrality_cache_impl.rs
//
// Inherent impl of `GraphCentralityCache`.

use std::collections::HashMap;

use super::GraphCentralityCache;

impl GraphCentralityCache {
    /// Wrap a per-drawer centrality snapshot.
    pub fn new(scores: HashMap<String, f32>) -> Self {
        Self { scores }
    }

    /// Number of drawers in the snapshot. Diagnostic accessor surfaced in the
    /// producer's tick log.
    pub fn count(&self) -> usize {
        self.scores.len()
    }
}
