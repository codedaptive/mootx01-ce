// topology_analysis/graph_topology_node.rs
//
// The `GraphTopologyNode` struct.

// MARK: output types

/// A node in the estate topology graph. `community_id: -1` is the
/// "no community" sentinel carried by dead nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphTopologyNode {
    pub id: String,
    pub community_id: i64,
    /// Eigenvalue centrality normalised to [0, 1].
    pub centrality: f64,
    /// ISO-8601 event time (recency signal).
    pub last_active_ts: Option<String>,
    /// ISO-8601 ingest timestamp (`filed_at`) — the alive(t) boundary.
    pub created_ts: Option<String>,
    /// ISO-8601 tombstone instant; None = alive now (or unresolved for a
    /// dead node, which the -1 sentinel still marks dead).
    pub tombstoned_ts: Option<String>,
    /// FDC/UDC classification code of the drawer this node represents.
    /// None when the drawer is unanchored (empty-string `udc_code` from the
    /// input is normalised here to None — empty strings never cross this
    /// boundary). Dead nodes (-1 sentinel) retain their code: the field is
    /// informational and independent of alive/dead state.
    pub udc_code: Option<String>,
    /// The drawer's sensitivity spelling, carried from the input on live and
    /// dead nodes alike.
    pub sensitivity: Option<String>,
}
