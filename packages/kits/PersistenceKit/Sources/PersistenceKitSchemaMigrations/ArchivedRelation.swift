import PersistenceKit

public struct ArchivedRelation: Sendable, Hashable {
    public let sourceSchema: String
    public let sourceName: String
    public let archivedName: String

    public init(sourceSchema: String, sourceName: String, archivedName: String) {
        self.sourceSchema = sourceSchema
        self.sourceName = sourceName
        self.archivedName = archivedName
    }
}
