// codechi:test rit
//! Argument and unknown-tool errors through the live v2 dispatcher, against
//! the shared fixture `Tests/Conformance/aria_v2_argument_error_parity.json`.
//! Each case names a tools/call (tool, arguments) and what a client receives:
//! the JSON-RPC error (code, top-level message, and the structured data: code,
//! path, message, allowed, correction, with no `data` member when the fixture
//! has none), or for an argument rejected after decode, the refusal's
//! `structuredContent.error`. The fixture is the wire contract: this port
//! matches it value for value (parsed JSON; key order is not compared),
//! `data.path` (JSONPath in both ports) included.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use serde_json::Value;

fn call(dispatcher: &Dispatcher, name: &str, arguments: &Value) -> Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

#[test]
fn every_fixture_call_is_answered_with_the_fixture_jsonrpc_error() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../Tests/Conformance/aria_v2_argument_error_parity.json"
    ))
    .expect("argument error parity fixture must parse");
    let cases = fixture["cases"].as_array().expect("cases array");
    assert!(cases.len() >= 22);
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory_bare(), "ARIA_MCP_Rust", "test", "test-serial", None);
    for case in cases {
        let label = case["label"].as_str().unwrap_or("?");
        let tool = case["tool"].as_str().expect("tool");
        let response = call(&dispatcher, tool, &case["arguments"]);
        if case.get("refusal").is_some() {
            assert!(response.get("error").is_none(), "{label} ({tool}): expected a refusal, got {response}");
            assert_eq!(response["result"]["isError"], true, "{label} ({tool}): {response}");
            assert_eq!(response["result"]["structuredContent"]["error"], case["refusal"], "{label} ({tool}): {response}");
        } else {
            // The whole error object, value for value, so an extra or missing
            // member fails too. `data.path` is JSONPath in both ports
            // (DECISION_ARIA_IDENTIFIER_CONVENTIONS_2026-09-11).
            assert_eq!(response["error"], case["error"], "{label} ({tool}): {response}");
        }
    }
}
