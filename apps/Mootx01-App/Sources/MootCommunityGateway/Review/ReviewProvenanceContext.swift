import Foundation

// MARK: - ReviewProvenanceContext

/// The provenance fields shared by every item parsed out of one response —
/// passed to the parsers so each item can be stamped without re-rendering the
/// argument dictionary per row.
public struct ReviewProvenanceContext: Sendable, Equatable {
    public let surface: ReviewSurface
    public let arguments: [String: String]

    public init(surface: ReviewSurface, arguments: [String: String]) {
        self.surface = surface
        self.arguments = arguments
    }

    /// Stamp one item's provenance with its structured-row description.
    public func provenance(line: String) -> ReviewProvenance {
        ReviewProvenance(surface: surface, arguments: arguments, responseLine: line)
    }
}
