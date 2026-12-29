import PersistenceKit

extension SensitivityFilteredStorage {

    public func databaseHasUserTables() async throws -> Bool {
        try await base.databaseHasUserTables()
    }
}
