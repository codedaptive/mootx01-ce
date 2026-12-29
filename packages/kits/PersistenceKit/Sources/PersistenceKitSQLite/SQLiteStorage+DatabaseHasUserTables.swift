import PersistenceKit

extension SQLiteStorage {
    public func databaseHasUserTables() async throws -> Bool {
        !(try await backend.hasNoTables())
    }
}
