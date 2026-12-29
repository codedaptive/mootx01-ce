//! `text_result`: a successful tool result with one text block.

/// Successful MCP tool result with one text content block.
pub fn text_result(text: &str) -> serde_json::Value {
    serde_json::json!({
        "content": [{ "type": "text", "text": text }],
        "isError": false
    })
}
