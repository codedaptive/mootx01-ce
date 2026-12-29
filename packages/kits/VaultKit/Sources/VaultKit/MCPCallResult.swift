import Foundation

/// One tool result: the raw text content blocks the server returned. The pump
/// parses these with the Palace*Parsing helpers — it never guesses the inner
/// JSON shape here, keeping transport and parsing separate.
public struct MCPCallResult: Sendable, Equatable {
    /// The text payloads from the MCP `content` array, in order.
    public let textBlocks: [String]
    /// The raw `tools/list` (or other) result JSON, for callers that need the
    /// whole structured result rather than just text blocks (drift detection
    /// reads `tools/list` this way).
    public let rawResultJSON: Data

    public init(textBlocks: [String], rawResultJSON: Data) {
        self.textBlocks = textBlocks
        self.rawResultJSON = rawResultJSON
    }
}
