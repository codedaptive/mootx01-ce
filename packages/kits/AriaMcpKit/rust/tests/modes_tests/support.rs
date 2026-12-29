//! Shared setup for the modes tests: one `tools/call` through a dispatcher and
//! the reply text reader.

use aria_mcp::dispatcher::Dispatcher;
use serving_lib::JSONRPCRequest;

pub(super) fn tools_call_response(dispatcher: &Dispatcher, tool_name: &str, args_json: serde_json::Value) -> serde_json::Value {
    let raw = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": args_json
        }
    });
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(raw.clone()).unwrap()).expect("request must decode");
    let response = dispatcher.handle(&request);
    serde_json::from_slice::<serde_json::Value>(&response.encoded()).expect("response must serialize")
}

pub(super) fn response_text(response: &serde_json::Value) -> &str {
    response["result"]["content"][0]["text"].as_str().unwrap_or("")
}
