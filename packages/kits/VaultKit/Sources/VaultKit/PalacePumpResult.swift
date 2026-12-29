import Foundation

/// The result of a full pump run.
public struct PalacePumpResult: Sendable, Equatable {
    /// One result per note that was drained and written.
    public var items: [PalacePumpItemResult]
    /// Secret-tier drawers the substrate withheld from the export projection.
    /// Reported, never silent (symmetry with VaultKit's C-13 reporting).
    public var withheldSecretTier: Int

    public init(items: [PalacePumpItemResult] = [], withheldSecretTier: Int = 0) {
        self.items = items
        self.withheldSecretTier = withheldSecretTier
    }

    /// Notes that wrote AND verified by round-trip fetch.
    public var verifiedCount: Int { items.filter { $0.verified }.count }
    /// Notes whose write failed (no assigned id).
    public var failedCount: Int { items.filter { $0.drawerID == nil }.count }
}
