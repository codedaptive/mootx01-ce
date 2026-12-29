import PersistenceKit

extension SQLiteStorage {
    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await registerExisting(schema, checkingLayout: false)
    }
}
