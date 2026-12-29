// codechi:test zut
use crate::community::contract::empty_schema;
use serde_json::json;

#[test]
fn empty_schema_is_a_closed_object_with_no_properties() {
    assert_eq!(empty_schema(), json!({"additionalProperties":false,"properties":{},"type":"object"}));
}
