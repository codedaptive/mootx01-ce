import Foundation

/// Why an installed package record was refused: the record is malformed, a
/// file differs from its pin, or the directory holds a file the record does
/// not name.
public struct InstalledModelPackageError: Error, Equatable, Sendable, CustomStringConvertible {
    public let reason: String
    /// Stores `reason` as given. `description` returns it unchanged, so the text
    /// names the rule that was broken.
    public init(_ reason: String) { self.reason = reason }
    public var description: String { reason }
}
