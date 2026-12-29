//! The dispatch harness shared by the lens coverage pieces.

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;
use serde_json::json;

// ---------------------------------------------------------------------------
// Test harness
// ---------------------------------------------------------------------------

/// Builds a single-estate dispatcher. No extra estates are registered in the
/// coordinator.
pub(super) fn make_dispatcher() -> Dispatcher {
    let registry = EstateRegistry::new_inmemory();
    Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None)
        .with_posture(EstatePosture::Live)
}

/// Wraps arguments into a well-formed `tools/call` JSON-RPC 2.0 request.
pub(super) fn tools_call(name: &str, arguments: serde_json::Value) -> JSONRPCRequest {
    JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": name,
            "arguments": arguments
        }
    })).unwrap())
    .expect("tools/call request must decode")
}

/// Dispatches `request` through `Dispatcher::handle`, serializes the
/// `JSONRPCResponse`, asserts the response carries a `result` (not a protocol
/// `error`), and returns the `result` value for further inspection.
///
/// A protocol-level `error` response means the tool was not found in the v2
/// catalog or a JSON-RPC framing error occurred — either is a hard failure.
pub(super) fn dispatch_and_unwrap(dispatcher: &Dispatcher, request: JSONRPCRequest) -> serde_json::Value {
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("JSONRPCResponse must serialize");
    assert!(
        response.get("error").is_none(),
        "expected a result response, not a JSON-RPC protocol error; full response: {response:?}"
    );
    response["result"].clone()
}
