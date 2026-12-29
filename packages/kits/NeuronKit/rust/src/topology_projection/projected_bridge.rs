// topology_projection/projected_bridge.rs
//
// The `ProjectedBridge` struct.

#[derive(Debug, Clone)]
pub(crate) struct ProjectedBridge {
    pub level: String,
    pub source_key: String,
    pub target_key: String,
    pub edge_type: String,
    pub weight: f64,
    pub edge_count: usize,
}
