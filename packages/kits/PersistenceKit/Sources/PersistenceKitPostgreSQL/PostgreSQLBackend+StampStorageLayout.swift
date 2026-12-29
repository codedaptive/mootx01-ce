import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    package func stampStorageLayout(connection conn: PostgresConnection) async throws {
        let layout = StorageLayoutLedger.version
        guard try await readSchemaVersion(kitID: StorageLayoutLedger.kitID, connection: conn) < layout else { return }
        try await writeSchemaVersion(layout, kitID: StorageLayoutLedger.kitID, connection: conn)
        if try await readSchemaVersion(connection: conn) < layout {
            try await writeSchemaVersion(layout, key: "schema_version", connection: conn)
        }
    }
}
