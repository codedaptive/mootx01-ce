import Foundation

// MARK: - ReviewProvenance

/// Where one item came from: the tool, the arguments it was called with, and
/// the verbatim response line the item was parsed out of.
///
/// `arguments` is a flat `[String: String]` rather than the `JSONValue` shape
/// the tool call actually takes, because provenance is a display/audit record —
/// it must be `Codable` for the moot-mgr JSON path and stable to diff. Values are
/// rendered with `String(describing:)` at capture time.
public struct ReviewProvenance: Codable, Sendable, Equatable {
    /// The ARIA tool that produced this item.
    public let surface: ReviewSurface
    /// The arguments the surface was called with, stringified for audit.
    public let arguments: [String: String]
    /// The verbatim response line this item was parsed from. Kept whole so a
    /// consumer can show the raw substrate output beside the parsed item.
    public let responseLine: String

    public init(surface: ReviewSurface, arguments: [String: String] = [:], responseLine: String) {
        self.surface = surface
        self.arguments = arguments
        self.responseLine = responseLine
    }
}
