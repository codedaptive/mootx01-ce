use crate::bridge::BridgeServer;
use serde_json::Value;

impl BridgeServer {
    /// True when a backend's response line is a JSON-RPC `error` or a tool
    /// result flagged `isError: true`. Unparseable text counts as failed.
    pub fn is_failed_tool_response(response: &str) -> bool {
        let Ok(parsed) = serde_json::from_str::<Value>(response) else {
            return true;
        };
        if parsed.get("error").is_some() {
            return true;
        }
        parsed
            .get("result")
            .and_then(|r| r.get("isError"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
}
