import Foundation

/// The outcome of one note's pump: the source key, the assigned noun id it
/// landed in, and whether it verified by round-trip fetch.
public struct PalacePumpItemResult: Sendable, Equatable {
    /// The note's `stableSourceKey` (its origin identity).
    public let sourceKey: String
    /// The assigned noun id from MemPalace (drawer id, tunnel id, triple id,
    /// or entry id, depending on the noun written). nil only when the write
    /// itself failed.
    public let drawerID: String?
    /// True when a `get_drawer` fetch of `drawerID` returned the content the
    /// pump wrote.
    public let verified: Bool

    public init(sourceKey: String, drawerID: String?, verified: Bool) {
        self.sourceKey = sourceKey
        self.drawerID = drawerID
        self.verified = verified
    }
}
