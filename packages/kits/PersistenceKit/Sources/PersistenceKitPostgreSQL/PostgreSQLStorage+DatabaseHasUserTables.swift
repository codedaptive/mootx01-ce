import PersistenceKit

extension PostgreSQLStorage {
    public func databaseHasUserTables() async throws -> Bool {
        try await withPostgresRedaction(pool.secretForms) { try await backend.databaseHasUserTables() }
    }
}
