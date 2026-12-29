// codechi:test rit
use super::wire_uuids;
use serde_json::json;
use uuid::Uuid;

#[test]
fn uuid_validation_checks_unknown_fields_before_uuid_order() {
    let error = wire_uuids(&json!({"extra":1}), "tool", ["first", "second"]).unwrap_err();
    assert_eq!((error.code, error.message.as_str()), (-32602, "tool: unknown argument field 'extra'"));
    let error = wire_uuids(&json!({"second":"bad"}), "tool", ["first", "second"]).unwrap_err();
    assert_eq!((error.code, error.message.as_str()), (-32602, "tool: 'first' must be a valid UUID string"));
    let error = wire_uuids(&json!({"first":"00000000-0000-4000-8000-000000000001", "second":"bad"}), "tool", ["first", "second"]).unwrap_err();
    assert_eq!((error.code, error.message.as_str()), (-32602, "tool: 'second' must be a valid UUID string"));
}

#[test]
fn uuid_validation_accepts_canonical_strings_in_field_order() {
    assert_eq!(wire_uuids(&json!({"first":"00000000-0000-4000-8000-000000000001", "second":"00000000-0000-4000-8000-000000000002"}), "tool", ["first", "second"]).unwrap(),
        [Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap(), Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap()]);
}
