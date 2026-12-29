/// An error raised while talking to the MCP server.
#[derive(Debug)]
pub enum McpClientError {
    /// Spawning or doing I/O with the server process failed.
    Io(std::io::Error),
    /// The server returned a JSON-RPC error or a malformed response.
    Protocol(String),
}

impl std::fmt::Display for McpClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            McpClientError::Io(e) => write!(f, "MCP client I/O error: {e}"),
            McpClientError::Protocol(m) => write!(f, "MCP protocol error: {m}"),
        }
    }
}

impl std::error::Error for McpClientError {}

impl From<std::io::Error> for McpClientError {
    fn from(e: std::io::Error) -> Self {
        McpClientError::Io(e)
    }
}
