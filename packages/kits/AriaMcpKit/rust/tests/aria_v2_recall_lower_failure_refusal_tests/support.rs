//! Setup shared by the recall lower-failure refusal tests: the `tools/call`
//! helper and the full `recall_unavailable` refusal assertion.

use aria_mcp::dispatcher::Dispatcher;
use serving_lib::JSONRPCRequest;
use serde_json::{json, Value};

/// The recall lower-failure refusal message, verbatim from the Swift port.
const RECALL_UNAVAILABLE_MESSAGE: &str =
    "The requested recall or lens operation is unavailable in the selected estate.";

pub(super) fn call_tool(dispatcher: &Dispatcher, tool: &str, arguments: Value) -> Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": tool, "arguments": arguments},
    })).unwrap())
    .expect("JSON-RPC request");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("JSON-RPC response")
}

/// Asserts the full recall lower-failure refusal: a v2 refusal (not a
/// JSON-RPC error), code, message and retryable.
pub(super) fn assert_recall_unavailable(response: &Value) {
    assert!(response.get("error").is_none(), "expected a v2 refusal, not a JSON-RPC error: {response}");
    assert_eq!(response["result"]["isError"], true, "{response}");
    let error = &response["result"]["structuredContent"]["error"];
    assert_eq!(error["code"], "recall_unavailable", "{response}");
    assert_eq!(error["message"], RECALL_UNAVAILABLE_MESSAGE, "{response}");
    assert_eq!(error["retryable"], false, "{response}");
}
