// graph_centrality/graph_cache_for_graph_centrality_cache.rs
//
// `GraphCache` for `GraphCentralityCache`.

use genius_locus_kit::GraphCache;

use super::GraphCentralityCache;

impl GraphCache for GraphCentralityCache {
    /// The centrality score for `drawer_id`, or 0.0 when the drawer is not in
    /// the snapshot. A pure map lookup — no estate traversal, honouring the
    /// candidate-frontier-lookup-only contract (spec §15).
    fn graph_score(&self, drawer_id: &str) -> f32 {
        self.scores.get(drawer_id).copied().unwrap_or(0.0)
    }
}
