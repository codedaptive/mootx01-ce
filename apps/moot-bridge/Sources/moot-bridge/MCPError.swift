/// An error raised while talking to an MCP backend.
struct MCPError: Error, Sendable, CustomStringConvertible {
    let description: String
}
