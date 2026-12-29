@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    func hasEstateTable(_ name: String, connection conn: PostgresConnection) async throws -> Bool {
        let rows = try await conn.executeParameterized("""
            SELECT 1 FROM pg_catalog.pg_class c
            JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname = $1 AND c.relname = $2 AND c.relkind IN ('r', 'p')
            """, bindings: [.text(PostgreSQLStorage.estateSchemaName), .text(name)], logger: logger)
        for try await _ in rows { return true }
        return false
    }
}
