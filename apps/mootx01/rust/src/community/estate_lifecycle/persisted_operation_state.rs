//! `PersistedOperationState`: the `operation-state.json` sidecar.
//!
//! No test file of its own: a plain record with no behaviour;
//! `tests/integration/community_estate_lifecycle/read_json.rs` covers a
//! sidecar missing a field.

use serde::{Deserialize, Serialize};

use super::operation_kind::OperationKind;

/// `operation-state.json`: the one in-progress or cancelled operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedOperationState {
    pub kind: OperationKind,
    #[serde(rename = "operationID")]
    pub operation_id: String,
    #[serde(rename = "planID")]
    pub plan_id: String,
    #[serde(rename = "completedUnits")]
    pub completed_units: i64,
    #[serde(rename = "totalUnits")]
    pub total_units: i64,
    #[serde(rename = "estateID")]
    pub estate_id: String,
    #[serde(rename = "estateName")]
    pub estate_name: String,
    #[serde(rename = "sourceVersion")]
    pub source_version: String,
    #[serde(rename = "targetVersion")]
    pub target_version: String,
    pub resumable: bool,
}
