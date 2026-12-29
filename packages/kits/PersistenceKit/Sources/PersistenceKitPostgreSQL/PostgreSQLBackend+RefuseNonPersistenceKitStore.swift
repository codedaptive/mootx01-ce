import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    @discardableResult
    package func refuseNonPersistenceKitStore(connection conn: PostgresConnection) async throws -> Bool {
        if try await hasNoTables(connection: conn) { return false }
        if try await hasEstateTable("_storagekit_meta", connection: conn) { return true }
        if try await hasEstateTable("_storagekit_audit", connection: conn) { return true }
        throw StorageError.notAPersistenceKitStore(location: "schema \(PostgreSQLStorage.estateSchemaName)")
    }
}
