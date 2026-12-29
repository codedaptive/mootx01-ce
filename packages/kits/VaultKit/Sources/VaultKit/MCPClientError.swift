import Foundation

/// An error raised while talking to the MCP server.
public struct MCPClientError: Error, Sendable, CustomStringConvertible {
    public enum Code: String, Sendable {
        case transport
        case unsupportedPlatform
    }

    public let code: Code
    public let description: String

    public init(_ description: String, code: Code = .transport) {
        self.code = code
        self.description = description
    }

    public static let unsupportedPlatform = MCPClientError(
        "MCP stdio transport is unavailable on this platform",
        code: .unsupportedPlatform)
}
