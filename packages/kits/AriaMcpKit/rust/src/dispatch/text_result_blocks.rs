//! `text_result_blocks`: a successful tool result with ordered text blocks.

/// Successful MCP tool result carrying ordered text content blocks.
pub fn text_result_blocks(blocks: &[String]) -> serde_json::Value {
    serde_json::json!({
        "content": blocks
            .iter()
            .map(|block| serde_json::json!({ "type": "text", "text": block }))
            .collect::<Vec<_>>(),
        "isError": false
    })
}
