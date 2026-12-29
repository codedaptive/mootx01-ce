import PersistenceKit

extension FederationStateActor {
    static func ensureFedSyncMetaTable(storage: any Storage) async throws {
        try await storage.open(schema: fedSyncSchemaDeclaration)
    }
}
