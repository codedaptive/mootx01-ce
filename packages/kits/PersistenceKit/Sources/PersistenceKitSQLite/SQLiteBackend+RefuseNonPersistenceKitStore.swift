import PersistenceKit

extension SQLiteBackend {
    @discardableResult
    package func refuseNonPersistenceKitStore() throws -> Bool {
        if try hasNoTables() { return false }
        guard try hasMigrationsLedger() || mainHasBaseTable("_storagekit_audit") else {
            throw StorageError.notAPersistenceKitStore(location: connection.url.path)
        }
        return true
    }
}
