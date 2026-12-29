// topology_analysis/graph_topology_type.rs
//
// The `GraphTopology` struct.

use super::{GraphTopologyNode, GraphTopologyEdge, GraphTopologyCommunity};

/// Full topology snapshot for one estate.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphTopology {
    pub nodes: Vec<GraphTopologyNode>,
    pub edges: Vec<GraphTopologyEdge>,
    /// Number of distinct Louvain communities detected.
    pub community_count: usize,
    /// Per-community summaries, sorted by size descending then id ascending.
    pub communities: Vec<GraphTopologyCommunity>,
}
