// ARIA_MCPDispatcher+ServerInfo.swift

extension ARIA_MCPDispatcher {
    /// Server identity surfaced in the `initialize` response. The
    /// MCP spec lets clients display this so users can tell which
    /// server they connected to.
    public struct ServerInfo: Sendable {
        public let name: String
        public let version: String

        public init(name: String, version: String) {
            self.name = name
            self.version = version
        }
    }
}
