import Foundation

/// The cue pointed at nothing: `anchorID` was not in the recalled set.
/// Thrown from `PartialCueRecall.run` (COGNITIONKIT_INTERFACE § 4).
public struct AnchorNotInRecalledSetError: Error, Equatable, CustomStringConvertible {
    public let anchorID: String
    public init(anchorID: String) {
        self.anchorID = anchorID
    }

    /// The Rust `Display` text of the same error, byte for byte (SPEC § 6).
    public var description: String {
        "AnchorNotInRecalledSetError: anchor drawer '\(anchorID)' not in recalled set"
    }
}
