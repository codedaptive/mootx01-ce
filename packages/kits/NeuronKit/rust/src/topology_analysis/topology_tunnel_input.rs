// topology_analysis/topology_tunnel_input.rs
//
// The `TopologyTunnelInput` struct.

/// One tunnel, reduced to the fields topology analysis reads. Tunnels with
/// either endpoint absent contribute nothing to the graph.
#[derive(Clone, Debug, PartialEq)]
pub struct TopologyTunnelInput {
    pub source_drawer_id: Option<String>,
    pub target_drawer_id: Option<String>,
    pub filed_at: i64,
    /// None = live. A dead tunnel appears as an edge with `tombstonedTs`
    /// set but never enters the community adjacency.
    pub tombstoned_at: Option<i64>,
    /// Kind wire spelling (supersedes … parent); passed through to the edge.
    pub kind: Option<String>,
    /// Lifecycle wire spelling (active, proposed, superseded, withdrawn).
    pub lifecycle: Option<String>,
    /// Strength wire spelling (weak, normal, strong, loadBearing).
    pub strength: Option<String>,
    pub contested: bool,
    pub retired: bool,
    pub endorsed: bool,
    /// Sensitivity wire spelling (normal, elevated, restricted, secret).
    pub sensitivity: Option<String>,
}
