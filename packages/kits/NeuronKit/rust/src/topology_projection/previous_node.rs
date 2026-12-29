// topology_projection/previous_node.rs
//
// The `PreviousNode` struct.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PreviousNode {
    pub(super) id: String,
    #[serde(default)]
    pub(super) community_key: Option<String>,
    #[serde(default)]
    pub(super) fold_key: Option<String>,
    #[serde(default)]
    pub(super) x: Option<f64>,
    #[serde(default)]
    pub(super) y: Option<f64>,
    #[serde(default)]
    pub(super) z: Option<f64>,
}
