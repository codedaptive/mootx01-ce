// codechi:test rit
use serde_json::json;
use super::value::check_value;

#[test]
fn integer_minimum_rejects_zero_but_accepts_one() {
    let schema = json!({"type":"integer", "minimum":1});
    assert!(check_value(&json!(0), schema.as_object().unwrap(), "limit").is_err());
    assert!(check_value(&json!(1), schema.as_object().unwrap(), "limit").is_ok());
}
