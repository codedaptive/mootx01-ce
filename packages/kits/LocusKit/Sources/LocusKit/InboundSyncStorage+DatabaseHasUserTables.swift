import PersistenceKit

extension InboundSyncStorage {

    public func databaseHasUserTables() async throws -> Bool {
        try await base.databaseHasUserTables()
    }
}
