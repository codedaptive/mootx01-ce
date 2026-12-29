// codechi:test zit
use crate::community::estate_lifecycle::state::migrating;
use crate::community::estate_lifecycle::{OperationKind, PersistedOperationState};
use serde_json::{json, Value};

#[test]
fn migrating_rebuilds_progress_with_the_source_version_as_the_estate_schema() {
    let operation = PersistedOperationState {
        kind: OperationKind::Migrating,
        operation_id: "op".into(),
        plan_id: "plan".into(),
        completed_units: 4,
        total_units: 10,
        estate_id: "estate".into(),
        estate_name: "Home".into(),
        source_version: "1.0".into(),
        target_version: "1.1".into(),
        resumable: true,
    };
    assert_eq!(Value::Object(migrating(&operation)), json!({"state":"migrating","progress":{
        "operationID":"op","plan":{"id":"plan","estate":{"id":"estate","name":"Home","schemaVersion":"1.0"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"Preserves canonical records while adding Community 1.1 policy metadata."},"completedUnits":4,"totalUnits":10
    }}));
}
