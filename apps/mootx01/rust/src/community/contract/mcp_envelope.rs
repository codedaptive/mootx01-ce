//! `mcp_envelope`: the MCP `tools/call` result around one state object.

use serde_json::{json, Map, Value};

use super::sorted_json_text::sorted_json_text;

/// The MCP `tools/call` result: one text frame holding `sorted_json_text` of
/// the state, and the state itself as `structuredContent` (Swift
/// `LifecycleMCPResponse.wrap`).
pub fn mcp_envelope(state: Map<String, Value>) -> Value {
    let state = Value::Object(state);
    json!({
        "content": [{"type": "text", "text": sorted_json_text(&state)}],
        "structuredContent": state,
    })
}

#[cfg(test)] #[path = "mcp_envelope_tests.rs"] mod tests;
