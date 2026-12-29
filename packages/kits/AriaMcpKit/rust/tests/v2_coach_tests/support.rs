//! Shared setup for the v2 coaching tests: the dispatcher, one `tools/call`
//! through it, and the reply readers.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;

pub(super) fn make_dispatcher() -> Dispatcher {
    // Five-arg constructor: registry, aria_name, client_name, serial, advisory.
    Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None)
}

/// Send a tools/call request through the dispatcher and return the serialised
/// response value.
pub(super) fn call(dispatcher: &Dispatcher, tool: &str, args: serde_json::Value) -> serde_json::Value {
    let raw = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": args }
    });
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(raw.clone()).unwrap()).expect("request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

/// Extract content[0].text from a tools/call response.
pub(super) fn text(response: &serde_json::Value) -> &str {
    response["result"]["content"][0]["text"].as_str().unwrap_or("")
}

/// Extract structuredContent["hint"] from a tools/call response, if present.
pub(super) fn hint_field(response: &serde_json::Value) -> Option<&str> {
    response["result"]["structuredContent"]["hint"].as_str()
}

/// True when the response has isError:true at the result level.
pub(super) fn is_error(response: &serde_json::Value) -> bool {
    response["result"]["isError"].as_bool() == Some(true)
}
