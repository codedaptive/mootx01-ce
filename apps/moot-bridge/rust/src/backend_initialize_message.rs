/// The MCP `initialize` request the bridge sends to a backend at startup so the
/// first real tools/call is not rejected for a missing handshake. id 0 lives on
/// the backend's own (disjoint) id space.
pub(crate) fn backend_initialize_message() -> String {
    serde_json::json!({
        "jsonrpc": "2.0", "id": 0, "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "moot-bridge", "version": "0.1.0" }
        }
    })
    .to_string()
}
