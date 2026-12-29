// codechi:test rit
use serde_json::json;
use super::exclusive_groups::check_exclusive_groups;

#[test]
fn exactly_one_alternative_is_required() {
    let schema = json!({"oneOf": [
        {"required":["query"], "not":{"required":["near"]}},
        {"required":["near"], "not":{"required":["query"]}}
    ]});
    assert!(check_exclusive_groups(&schema, json!({"query":"hello"}).as_object().unwrap()).is_ok());
    assert!(check_exclusive_groups(&schema, json!({}).as_object().unwrap()).is_err());
    assert!(check_exclusive_groups(&schema, json!({"query":"hello", "near":"id"}).as_object().unwrap()).is_err());
}
