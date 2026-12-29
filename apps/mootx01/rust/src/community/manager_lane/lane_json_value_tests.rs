// codechi:test rit
use super::lane_json_value;
use serde_json::json;
use serving_lib::{JSONRPCError, JsonValue};

#[test]
fn lane_json_value_converts_or_answers_an_internal_error() {
    let nested_128_deep = (0..127).fold(json!([]), |inner, _| json!([inner]));
    let rows = [
        ("integer", json!(7), Ok(JsonValue::Integer(7))),
        (
            "array nested 128 deep",
            nested_128_deep,
            Err(JSONRPCError { code: -32603, message: "JSON nesting deeper than 127 levels".to_owned(), data: None }),
        ),
    ];
    for (name, input, expected) in rows {
        assert_eq!(lane_json_value(input), expected, "{name}");
    }
}
