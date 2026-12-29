// codechi:test zut
use crate::community::contract::validate_empty;
use serde_json::json;

#[test]
fn empty_argument_tools_name_every_extra_field_sorted() {
    let error = validate_empty(&json!({"b": 1, "a": 2}), "tool").unwrap_err();
    assert_eq!(error.message, "tool: unexpected argument field(s): a, b");
}
