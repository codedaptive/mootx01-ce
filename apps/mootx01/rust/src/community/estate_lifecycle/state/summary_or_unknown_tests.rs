// codechi:test zit
use crate::community::estate_lifecycle::state::summary_or_unknown;
use crate::community::estate_lifecycle::EstateMetadata;
use serde_json::json;

#[test]
fn summary_or_unknown_names_from_metadata_or_unknown_at_schema_1_1() {
    let metadata = EstateMetadata {
        name: "Home".into(),
        schema_version: "1.0".into(),
        receipt_id: "30000000-0000-0000-0000-000000000001".into(),
    };
    assert_eq!(summary_or_unknown("id", Some(metadata)), json!({"id":"id","name":"Home","schemaVersion":"1.0"}));
    assert_eq!(summary_or_unknown("id", None), json!({"id":"id","name":"Unknown","schemaVersion":"1.1"}));
}
