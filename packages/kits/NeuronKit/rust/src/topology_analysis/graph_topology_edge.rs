// topology_analysis/graph_topology_edge.rs
//
// The `GraphTopologyEdge` struct.

/// An edge in the estate topology graph. edge_type "tunnel" = explicit
/// LocusKit tunnel, one edge per tunnel row with both endpoints, live or dead, carrying that
/// tunnel's kind, lifecycle, strength, contested/retired/endorsed flags and
/// sensitivity from its input; "kgFact" = derived shared-subject bond
/// (created_ts and tombstoned_ts always None — no single ingest instant, live
/// facts only); "lattice" = derived classification overlay (star from
/// earliest-filedAt hub, weight 0.2, all timestamps None — not Louvain input).
/// kgFact and lattice edges carry no tunnel attributes (None / false).
#[derive(Clone, Debug, PartialEq)]
pub struct GraphTopologyEdge {
    pub source: String,
    pub target: String,
    pub edge_type: &'static str,
    pub weight: f64,
    pub created_ts: Option<String>,
    pub tombstoned_ts: Option<String>,
    pub kind: Option<String>,
    pub lifecycle: Option<String>,
    pub strength: Option<String>,
    pub contested: bool,
    pub retired: bool,
    pub endorsed: bool,
    pub sensitivity: Option<String>,
}
