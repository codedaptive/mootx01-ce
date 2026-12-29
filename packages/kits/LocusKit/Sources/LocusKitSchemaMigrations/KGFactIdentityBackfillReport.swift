public struct KGFactIdentityBackfillReport: Sendable, Equatable {
    public var scanned: Int = 0
    public var localDrawerIDs: Int = 0
    public var inheritanceApplied: Int = 0
    public var hostIdentities: Int = 0
    public var foreignPalaceKeys: Int = 0
    public var tripleIDs: Int = 0
    public var unclassified: Int = 0

    public init() {}
}
