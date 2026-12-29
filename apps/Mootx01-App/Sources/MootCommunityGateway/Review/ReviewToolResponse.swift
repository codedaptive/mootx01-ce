import Foundation
import AriaMCPWire
import ServingLib

// MARK: - ReviewToolResponse

/// One tool response, reduced to what the review layer needs.
public struct ReviewToolResponse: Sendable, Equatable {
    /// Concatenated text of the response's content blocks.
    public let text: String
    /// The whole v2 structuredContent envelope: surface_version, tool, data,
    /// and meta. Every review surface supplies its rows under data; decoders
    /// read those rows, never the display text. Nil means no structured block.
    public let structured: JSONValue?
    /// True when the substrate or the ARIA surface refused the call. Builders
    /// turn a refusal into a section notice — they never throw and never retry.
    public let isError: Bool

    public init(text: String, structured: JSONValue? = nil, isError: Bool) {
        self.text = text
        self.structured = structured
        self.isError = isError
    }
}
