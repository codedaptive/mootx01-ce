import PersistenceKit

extension SQLiteBackend {
    package func stampStorageLayout() throws {
        guard try currentSchemaVersion(kitID: StorageLayoutLedger.kitID) < StorageLayoutLedger.version else { return }
        try recordSchemaVersion(kitID: StorageLayoutLedger.kitID, version: StorageLayoutLedger.version)
    }
}
