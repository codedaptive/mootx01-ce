/// One tool result: the text content blocks the server returned, plus the raw
/// result JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCallResult {
    /// The text payloads from the MCP `content` array, in order.
    pub text_blocks: Vec<String>,
    /// The raw result JSON (drift detection reads `tools/list` this way).
    pub raw_result_json: Vec<u8>,
}
