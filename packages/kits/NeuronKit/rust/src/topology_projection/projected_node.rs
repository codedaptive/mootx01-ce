// topology_projection/projected_node.rs
//
// The `ProjectedNode` struct.

#[derive(Debug, Clone)]
pub(crate) struct ProjectedNode {
    pub community_key: Option<String>,
    pub fold_key: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub representative: bool,
}
