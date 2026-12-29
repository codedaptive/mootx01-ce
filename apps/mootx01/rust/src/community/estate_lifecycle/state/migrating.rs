//! `migrating`: the progress of the stored migration operation.

use serde_json::{json, Map, Value};

use super::object::object;
use super::summary::summary;
use crate::community::estate_lifecycle::PersistedOperationState;

const EXPECTED_EFFECT: &str = "Preserves canonical records while adding Community 1.1 policy metadata.";

/// Migrating progress rebuilt from the persisted operation; the plan's
/// estate carries the source version as its schema label.
pub(crate) fn migrating(operation: &PersistedOperationState) -> Map<String, Value> {
    object(json!({
        "state": "migrating",
        "progress": {
            "operationID": operation.operation_id,
            "plan": {
                "id": operation.plan_id,
                "estate": summary(&operation.estate_id, &operation.estate_name, &operation.source_version),
                "sourceVersion": operation.source_version,
                "targetVersion": operation.target_version,
                "expectedEffect": EXPECTED_EFFECT,
            },
            "completedUnits": operation.completed_units,
            "totalUnits": operation.total_units,
        },
    }))
}

#[cfg(test)] #[path = "migrating_tests.rs"] mod tests;
