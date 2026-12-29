// topology_projection/projected_fold.rs
//
// The `ProjectedFold` struct.

use super::Point;

#[derive(Debug, Clone)]
pub(crate) struct ProjectedFold {
    pub stable_key: String,
    pub community_key: String,
    pub size: usize,
    pub point: Point,
    pub representative_ids: Vec<String>,
    pub dominant_udc_code: String,
}
