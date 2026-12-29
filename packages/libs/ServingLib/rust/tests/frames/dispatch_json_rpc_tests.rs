// codechi:test zit
use std::collections::BTreeMap;

use serving_lib::{dispatch_json_rpc, JSONRPCResponse, JsonValue};

use super::support::{failure, parse_prefix_only, RecordingHandler, PARSE_PREFIX};

#[test]
fn dispatch_json_rpc_answers_each_body() {
    let tools_list = Some(JSONRPCResponse::ok(
        JsonValue::Integer(9),
        JsonValue::Object(BTreeMap::from([("method".to_owned(), JsonValue::String("tools/list".into()))])),
    ));
    let rows: [(&str, &str, Option<JSONRPCResponse>, usize); 4] = [
        ("parse error", "this is not json", failure(-32700, PARSE_PREFIX), 0),
        ("invalid envelope", r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
            failure(-32600, "Invalid Request: malformed JSON-RPC envelope"), 0),
        ("valid request", r#"{"jsonrpc":"2.0","id":9,"method":"tools/list"}"#, tools_list, 1),
        ("notification", r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, None, 1),
    ];
    for (name, body, expected, handled) in rows {
        let handler = RecordingHandler::default();
        let response = parse_prefix_only(dispatch_json_rpc(body.as_bytes(), &handler));
        assert_eq!(response, expected, "row: {name}");
        assert_eq!(handler.received.lock().unwrap().len(), handled, "row: {name}");
    }
}
