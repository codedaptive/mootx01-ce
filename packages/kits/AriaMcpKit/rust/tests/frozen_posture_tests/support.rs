//! Dispatcher helpers shared by the frozen posture tests: a dispatcher with an
//! injected posture, and one `tools/call` round trip.

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;
use serde_json::Value as JsonValue;

pub(super) fn make_dispatcher(registry: EstateRegistry, posture: EstatePosture) -> Dispatcher {
    Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None).with_posture(posture)
}

pub(super) fn tools_call(dispatcher: &Dispatcher, tool: &str, args: JsonValue) -> JsonValue {
    let raw = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": args }
    });
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(raw.clone()).unwrap()).expect("request must decode");
    let response = dispatcher.handle(&request);
    serde_json::from_slice::<serde_json::Value>(&response.encoded()).expect("response must serialize")
}
