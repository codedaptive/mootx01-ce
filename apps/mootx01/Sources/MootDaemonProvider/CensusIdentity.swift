import Foundation

/// The read-only identity block of a candidate (estate UUID, schema, anchor
/// counts), produced only through the injected `SourceEstateAccess` seam.
/// Carries identifiers and counts — never a path or key.
public struct CensusIdentity: Sendable, Equatable {
    /// The estate's identity UUID.
    public let estateIdentifier: UUID
    /// The estate's schema version.
    public let schemaVersion: UInt64
    /// Read-only anchor row counts (e.g. drawers, kg_facts) for receipt
    /// binding and post-copy verification.
    public let anchorCounts: [String: UInt64]

    public init(estateIdentifier: UUID, schemaVersion: UInt64, anchorCounts: [String: UInt64]) {
        self.estateIdentifier = estateIdentifier
        self.schemaVersion = schemaVersion
        self.anchorCounts = anchorCounts
    }
}
