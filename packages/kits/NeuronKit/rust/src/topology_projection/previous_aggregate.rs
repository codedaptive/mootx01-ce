// topology_projection/previous_aggregate.rs
//
// The `PreviousAggregate` struct.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PreviousAggregate {
    pub(super) stable_key: String,
    #[serde(default)]
    pub(super) x: Option<f64>,
    #[serde(default)]
    pub(super) y: Option<f64>,
    #[serde(default)]
    pub(super) z: Option<f64>,
}
