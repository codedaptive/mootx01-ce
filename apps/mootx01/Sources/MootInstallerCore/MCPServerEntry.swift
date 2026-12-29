// MCPServerEntry.swift
//
// MCP client registry: the legacy stdio entry shape. Overview: MCPClients.swift.

import Foundation

/// Legacy stdio entry shape for `mcpServers[<serverName>]`. The current
/// installer dispatches per-client shapes (HTTP, remote, stdio, TOML, YAML);
/// this type is only referenced by its own tests.
public struct MCPServerEntry: Sendable, Equatable, Codable {
    public let command: String
    public let args: [String]
    public let env: [String: String]

    public init(command: String, args: [String] = [], env: [String: String] = [:]) {
        self.command = command
        self.args = args
        self.env = env
    }
}
