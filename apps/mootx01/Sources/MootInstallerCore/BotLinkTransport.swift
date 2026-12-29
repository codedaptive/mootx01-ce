// BotLinkTransport.swift
//
// The one-shot MCP transport the botLink engine sends through.

import Foundation

/// A one-shot MCP transport: sends one JSON-RPC frame, returns the parsed
/// response object (or `nil` for a notification). Production wiring lives
/// in BotLinkCommand (URLSession POST for HTTP, McpOneShot for stdio);
/// tests inject canned closures.
public struct BotLinkTransport {
    /// `"http"` when the resident daemon answers, `"stdio"` when botLink
    /// spawns `serve`. Reported verbatim in `ping` output.
    public let kind: String
    /// The daemon base URL string for the HTTP transport; `nil` for stdio
    /// (ping omits `endpoint` rather than inventing one).
    public let endpoint: String?
    /// Send one frame; `expectID == nil` means notification (no response).
    public let send: (String, Any?) async throws -> [String: Any]?

    public init(
        kind: String,
        endpoint: String?,
        send: @escaping (String, Any?) async throws -> [String: Any]?
    ) {
        self.kind = kind
        self.endpoint = endpoint
        self.send = send
    }
}
