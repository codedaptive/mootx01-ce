// topology_projection/previous_snapshot.rs
//
// The `PreviousSnapshot` struct.

use serde::Deserialize;

use super::previous_node::PreviousNode;
use super::previous_aggregate::PreviousAggregate;

#[derive(Deserialize, Default)]
pub(super) struct PreviousSnapshot {
    #[serde(default)]
    pub(super) nodes: Vec<PreviousNode>,
    #[serde(default)]
    pub(super) communities: Vec<PreviousAggregate>,
    #[serde(default)]
    pub(super) folds: Vec<PreviousAggregate>,
    #[serde(default, rename = "coordinateFrameVersion")]
    pub(super) coordinate_frame_version: Option<i64>,
}
