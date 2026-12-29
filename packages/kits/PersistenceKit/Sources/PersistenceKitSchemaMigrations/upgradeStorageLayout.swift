import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitPostgreSQL
import PersistenceKitSQLite

public func upgradeStorageLayout(
    of storage: any Storage, admission: SchemaUpgradeAdmission?
) async throws -> StorageLayoutUpgradeReport {
    _ = try requireSchemaUpgradeAdmission(admission)
    guard let base = storage.schemaLadderBase() else {
        throw StorageError.featureGated(feature: "migrateSchema")
    }
    let current = StorageLayoutLedger.version
    switch base.storage {
    case let sqlite as SQLiteStorage:
        if try await sqlite.backend.storageLayoutVersion() < current {
            return try await sqlite.runStorageLayoutHop()
        }
    case let postgres as PostgreSQLStorage:
        if try await postgres.backend.storageLayoutVersion() < current {
            return try await postgres.runStorageLayoutHop()
        }
    case is InMemoryStorage:
        break
    default:
        throw StorageError.featureGated(feature: "migrateSchema")
    }
    return StorageLayoutUpgradeReport(fromVersion: current, toVersion: current, archivedRelations: [])
}
