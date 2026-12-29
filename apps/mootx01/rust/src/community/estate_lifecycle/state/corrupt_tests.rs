// codechi:test zit
use crate::community::estate_lifecycle::state::corrupt;
use crate::community::estate_lifecycle::EstateOpenFailure;
use serde_json::{json, Value};

#[test]
fn corrupt_reports_the_failure_diagnosis_and_the_one_restore_choice() {
    let estate = json!({"id":"id","name":"Unknown","schemaVersion":"1.1"});
    assert_eq!(Value::Object(corrupt(estate, EstateOpenFailure::KeyMismatch)), json!({
        "state":"corrupt", "estate":{"id":"id","name":"Unknown","schemaVersion":"1.1"},
        "diagnosis":"The estate encryption key does not match; key custody verification failed.",
        "choices":[{"id":"restore-last-good","title":"Restore last verified snapshot","consequence":"Replaces damaged canonical state with the last verified snapshot.","isDestructive":true}]
    }));
}
