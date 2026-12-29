//! `error_result`: a tool refusal result.

/// Tool refusal result that retains the call id for the client.
pub fn error_result(text: &str) -> serde_json::Value {
    serde_json::json!({
        "content": [{ "type": "text", "text": text }],
        "isError": true
    })
}
