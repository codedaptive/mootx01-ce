// topology_analysis/graph_topology_community.rs
//
// The `GraphTopologyCommunity` struct.

/// One detected Louvain community summarised for constellation labelling.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphTopologyCommunity {
    /// The Louvain community label — matches member nodes' `community_id`.
    pub id: i64,
    /// Number of live drawers assigned to this community.
    pub size: usize,
    /// Most frequent classified `udc_code` among members; frequency ties
    /// break lexicographically ascending; "" when every code is empty or "000".
    pub dominant_udc_code: String,
}
