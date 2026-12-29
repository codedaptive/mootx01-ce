// codechi:test rit
use serde_json::json;
use serving_lib::JsonValue;
use super::dispatcher_test_support::nested_130_levels;
use super::rpc_response::rpc_response;

#[test]
fn rpc_response_encodes_a_routed_result_at_any_depth() {
    let deep = format!("{}null{}", "[".repeat(130), "]".repeat(130));
    let cases = [
        ("shallow result", json!({"a": 1}), r#"{"jsonrpc":"2.0","id":1,"result":{"a":1}}"#.to_owned()),
        ("result nested 130 levels", nested_130_levels(), format!(r#"{{"jsonrpc":"2.0","id":1,"result":{deep}}}"#)),
    ];
    for (row, result, expected) in cases {
        let encoded = rpc_response(JsonValue::Integer(1), Ok(result)).encoded();
        assert_eq!(String::from_utf8(encoded).unwrap(), expected, "row: {row}");
    }
}
