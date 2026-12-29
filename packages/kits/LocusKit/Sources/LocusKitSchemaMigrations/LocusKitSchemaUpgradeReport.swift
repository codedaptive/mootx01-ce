public struct LocusKitSchemaUpgradeReport: Sendable, Equatable {
    public let storedVersion: Int
    public let reachedVersion: Int
    public let hopsApplied: [Int]
    public let identityBackfill: KGFactIdentityBackfillReport?

    public init(storedVersion: Int, reachedVersion: Int, hopsApplied: [Int], identityBackfill: KGFactIdentityBackfillReport?) {
        self.storedVersion = storedVersion
        self.reachedVersion = reachedVersion
        self.hopsApplied = hopsApplied
        self.identityBackfill = identityBackfill
    }
}
