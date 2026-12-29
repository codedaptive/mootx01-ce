// codechi:test rit
use std::collections::{BTreeMap, HashMap};

use loopback_http::HTTPResponse;
use serving_lib::{json_rpc_http_response, JSONRPCError, JSONRPCResponse, JsonValue};

#[test]
fn json_rpc_http_response_carries_the_frame_or_accepts_a_notification() {
    let json_headers = || HashMap::from([("Content-Type".to_owned(), "application/json".to_owned())]);
    let rows = [
        (None, HTTPResponse::new(202, HashMap::new(), Vec::new())),
        (
            Some(JSONRPCResponse::ok(
                JsonValue::Integer(1),
                JsonValue::Object(BTreeMap::from([("x".into(), JsonValue::Double(0.1))])),
            )),
            HTTPResponse::new(200, json_headers(), br#"{"jsonrpc":"2.0","id":1,"result":{"x":0.10000000000000001}}"#.to_vec()),
        ),
        (
            Some(JSONRPCResponse::failure(JsonValue::Null, JSONRPCError::new(-32700, "Parse error: x"))),
            HTTPResponse::new(
                200,
                json_headers(),
                br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error: x"}}"#.to_vec(),
            ),
        ),
    ];
    for (response, expected) in rows {
        assert_eq!(json_rpc_http_response(response.as_ref()), expected, "{response:?}");
    }
}
