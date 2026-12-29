public struct StorageLayoutUpgradeReport: Sendable, Equatable {
    public let fromVersion: Int
    public let toVersion: Int
    public let archivedRelations: [ArchivedRelation]
}
