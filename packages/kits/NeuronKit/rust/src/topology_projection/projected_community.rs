// topology_projection/projected_community.rs
//
// The `ProjectedCommunity` struct.

use super::Point;

#[derive(Debug, Clone)]
pub(crate) struct ProjectedCommunity {
    pub raw_id: i64,
    pub stable_key: String,
    pub size: usize,
    pub point: Point,
    pub fold_count: usize,
    pub representative_ids: Vec<String>,
    pub classification_purity: f64,
}
