import PersistenceKit

extension InMemoryStorage {
    public func databaseHasUserTables() async throws -> Bool {
        !(await stateActor.hasNoTables())
    }
}
