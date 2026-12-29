import PersistenceKit

extension SQLiteBackend {
    package func requireCurrentStorageLayout() throws {
        let layout = try currentSchemaVersion(kitID: StorageLayoutLedger.kitID)
        guard layout >= StorageLayoutLedger.version else {
            throw StorageLayoutLedger.requiresMigration(storedVersion: layout)
        }
    }
}
