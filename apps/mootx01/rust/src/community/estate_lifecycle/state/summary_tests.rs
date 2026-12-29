// codechi:test zut
use crate::community::estate_lifecycle::state::summary;
use serde_json::json;

#[test]
fn summary_carries_id_name_and_schema_version() {
    assert_eq!(
        summary("10000000-0000-0000-0000-000000000002", "Home", "1.0"),
        json!({"id":"10000000-0000-0000-0000-000000000002","name":"Home","schemaVersion":"1.0"})
    );
}
