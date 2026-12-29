use crate::bridge::BridgeServer;
use serde_json::{json, Value};

impl BridgeServer {
    /// A JSON-RPC PROTOCOL error for the client — an `error` member, not an
    /// `isError` tool result. Used only for frames the bridge refuses at the
    /// boundary; nothing is sent to any backend on this path.
    ///
    /// The id is null because a refused frame has no id the bridge can trust: it
    /// either failed to parse, or failed the envelope test, so any `id` bytes
    /// inside it are not a JSON-RPC id. JSON-RPC 2.0 prescribes a null id for
    /// exactly this case, and AriaMcpKit's `StdioServer` answers the same way —
    /// the bridge and the backends must give a client the same answer, or the
    /// client sees two different protocols depending on how far its frame
    /// happened to travel.
    ///
    /// This is distinct from `tool_error_line`, which reports bridge-TOOL misuse
    /// as a successful call carrying `isError: true`. A frame that is not a valid
    /// JSON-RPC message never reached a tool, so it cannot be reported as one.
    pub fn protocol_error_line(code: i64, message: &str) -> String {
        let envelope = json!({
            "jsonrpc": "2.0", "id": Value::Null,
            "error": { "code": code, "message": message }
        });
        serde_json::to_string(&envelope).unwrap_or_default()
    }
}
