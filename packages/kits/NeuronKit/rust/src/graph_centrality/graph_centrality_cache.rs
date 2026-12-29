// graph_centrality/graph_centrality_cache.rs
//
// The `GraphCentralityCache` struct.

use std::collections::HashMap;

/// Pre-built per-drawer graph-centrality cache for one estate.
///
/// Holds the eigenvalue-centrality score for every live drawer, computed by
/// the governor's `graph_centrality_duty` on a cadence. Implements the GLK
/// `recall::GraphCache` consumption trait: the `matrixAware` / `unionBest`
/// recall path reads `graph_score(drawer_id)` per candidate drawer to populate
/// the `graph` score column. Drawers absent from the snapshot score 0.0, which
/// is correct (a drawer with no structural edges has no centrality).
///
/// Immutable after construction — the producer builds a fresh cache each
/// cadence and re-registers it, so a registered cache never mutates under a
/// concurrent recall read.
pub struct GraphCentralityCache {
    /// drawer_id → eigenvalue centrality. Built once at construction.
    pub(super) scores: HashMap<String, f32>,
}
