// codechi:test rit
use serde_json::json;
use super::{diagnostics::run, super::call_test_support::with_call};

#[test]
fn diagnostics_refuses_a_malformed_estate_identifier() {
    with_call("moot_estate_status", |call| {
        let arguments = json!({"estate_id":"not-a-uuid"});
        assert_eq!(run(call, arguments.as_object().unwrap()), Err("Argument 'estate_id' must be a UUID.".to_owned()));
    });
}
