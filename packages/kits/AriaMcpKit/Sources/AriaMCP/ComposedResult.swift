import AriaMCPWire
import Foundation
import ServingLib

// MARK: - Composed Result

/// The full dual-format output from the composer: text payload and
/// structuredContent JSON. The text is the AI surface and audit fallback;
/// the structured block is the machine-consumption target.
public struct ComposedResult: Sendable {
    /// Text payload (the MCP `content[0].text` value).
    public let text: String
    /// structuredContent JSON value, or nil for surfaces that do not
    /// declare a structuredContent schema (S3/S4/S5/S6).
    public let structured: JSONValue?

    public init(text: String, structured: JSONValue? = nil) {
        self.text = text; self.structured = structured
    }
}
