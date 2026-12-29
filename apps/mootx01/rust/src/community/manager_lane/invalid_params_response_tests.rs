// codechi:test rit
use super::*;
use serde_json::{json, Value};

#[test]
fn invalid_params_response_carries_the_id_and_encodes_as_before() {
    let rows: [(Value, JsonValue, &[u8]); 2] = [
        (Value::Null, JsonValue::Null,
            br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32602,"message":"Invalid hosted estates request"}}"#),
        (json!("req-7"), JsonValue::String("req-7".into()),
            br#"{"jsonrpc":"2.0","id":"req-7","error":{"code":-32602,"message":"Invalid hosted estates request"}}"#),
    ];
    for (id, wire_id, bytes) in rows {
        let response = invalid_params_response(&id, "Invalid hosted estates request");
        assert_eq!(
            response,
            JSONRPCResponse::failure(wire_id, JSONRPCError::new(JSONRPCErrorCode::INVALID_PARAMS, "Invalid hosted estates request")),
            "{id}"
        );
        assert_eq!(String::from_utf8(response.encoded()).unwrap(), String::from_utf8(bytes.to_vec()).unwrap(), "{id}");
    }
}
