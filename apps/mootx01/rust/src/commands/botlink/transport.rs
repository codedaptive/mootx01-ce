use serde_json::Value;

/// One-shot MCP transport. Production wiring uses HTTP (daemon POST) or stdio
/// (serve subprocess). Tests inject canned closures for full engine coverage.
///
/// `kind` is "http" or "stdio", reported verbatim in ping output.
/// `endpoint` is the daemon base URL (HTTP transport) or None (stdio; ping
/// omits the `endpoint` key rather than inventing one).
/// `send(frame_bytes, expect_id)` sends one frame; expect_id=None means
/// notification (no response expected) → returns Ok(None).
pub struct Transport {
    pub kind: String,
    pub endpoint: Option<String>,
    pub send: Box<dyn FnMut(&[u8], Option<&Value>) -> Result<Option<Value>, String>>,
}
