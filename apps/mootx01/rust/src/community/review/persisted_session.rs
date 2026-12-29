//! `PersistedSession`: one stored session in the review sidecar, and the two
//! `completionState` values it is stored with.

use serde::{Deserialize, Serialize};

pub(super) const IN_PROGRESS: &str = "inProgress";
pub(super) const COMPLETED: &str = "completed";

/// One stored session. Fields are declared in byte order of their JSON names,
/// so the sidecar's keys are sorted as Swift's `.sortedKeys` writes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedSession {
    #[serde(rename = "appliedActionIDs")]
    pub applied_action_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub completed_at: Option<String>,
    pub completion_state: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub completion_summary: Option<String>,
    pub generated_at: String,
    pub kind: String,
    #[serde(rename = "resolvedGroupIDs")]
    pub resolved_group_ids: Vec<String>,
    #[serde(rename = "reversedActionIDs")]
    pub reversed_action_ids: Vec<String>,
    pub source_estate_state: String,
}

#[cfg(test)]
#[path = "persisted_session_tests.rs"]
mod tests;
