import PersistenceKit

extension GeniusLocusKitSchema {
    /// Open one component declaration on first use. A store that records the
    /// current composite version must already hold the component:
    /// `openExisting(_:on:)` registers it, or refuses with
    /// `EstateFormatError.migrationRequired` and writes nothing. Any other store
    /// (LocusOnly and CorpusOnly estates record no composite) opens it, creating
    /// its tables when they are absent.
    static func openComponent(_ schema: SchemaDeclaration, on storage: any Storage) async throws {
        if try await storage.currentSchemaVersion(for: kitID) == version {
            try await openExisting(schema, on: storage)
        } else {
            try await storage.open(schema: schema)
        }
    }
}
