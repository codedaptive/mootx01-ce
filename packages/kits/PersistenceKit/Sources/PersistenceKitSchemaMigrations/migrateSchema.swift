import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitPostgreSQL
import PersistenceKitSQLite

public func migrateSchema(
    of storage: any Storage, to schema: SchemaDeclaration, admission: SchemaUpgradeAdmission?
) async throws {
    _ = try requireSchemaUpgradeAdmission(admission)
    guard let base = storage.schemaLadderBase() else {
        throw StorageError.featureGated(feature: "migrateSchema")
    }
    switch base.storage {
    case let sqlite as SQLiteStorage:
        try await runSQLiteLadder(on: sqlite, to: schema)
    case let postgres as PostgreSQLStorage:
        try await runPostgreSQLLadder(on: postgres, to: schema)
    case let memory as InMemoryStorage:
        try await memory.runAdmittedLadder(schema)
    default:
        throw StorageError.featureGated(feature: "migrateSchema")
    }
}
