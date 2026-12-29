// codechi:test rit
use serde_json::json;
use super::validate_arguments::validate_arguments;
use serving_lib::JSONRPCError;

#[test]
fn unknown_provider_operation_is_method_not_found() {
    assert_eq!(validate_arguments("moot_dream", json!({}).as_object().unwrap(), "1.3.0"),
        Err(JSONRPCError::new(-32601, "Method not found: moot_dream")));
}
