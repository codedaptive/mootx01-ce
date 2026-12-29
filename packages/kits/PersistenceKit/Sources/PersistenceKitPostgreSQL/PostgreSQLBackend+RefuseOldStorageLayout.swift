@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    func refuseOldStorageLayout(connection conn: PostgresConnection) async throws {
        guard try await refuseNonPersistenceKitStore(connection: conn) else { return }
        try await requireCurrentStorageLayout(connection: conn)
    }
}
