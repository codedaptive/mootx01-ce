// topology_projection/projection.rs
//
// The `Projection` struct.

use std::collections::HashMap;

use super::{ProjectedNode, ProjectedCommunity, ProjectedFold, ProjectedBridge};

#[derive(Debug, Clone)]
pub(crate) struct Projection {
    pub nodes_by_id: HashMap<String, ProjectedNode>,
    pub communities: Vec<ProjectedCommunity>,
    pub folds: Vec<ProjectedFold>,
    pub bridges: Vec<ProjectedBridge>,
}
