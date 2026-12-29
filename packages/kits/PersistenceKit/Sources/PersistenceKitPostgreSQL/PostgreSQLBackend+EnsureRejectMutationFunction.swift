@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    package func ensureRejectMutationFunction(connection conn: PostgresConnection) async throws {
        let rows = try await conn.executeParameterized("""
            SELECT p.prosrc FROM pg_catalog.pg_proc p
            JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace
            WHERE n.nspname = $1 AND p.proname = '_storagekit_reject_mutation'
              AND p.pronargs = 0 AND p.prokind = 'f'
            """, bindings: [.text(PostgreSQLStorage.estateSchemaName)], logger: logger)
        for try await row in rows {
            let body = try row.makeRandomAccess()["prosrc"].decode(String.self, context: .default)
            if body == PostgreSQLSchemaEmitter.appendOnlyFunctionBody { return }
        }
        try await conn.executeSimple(PostgreSQLSchemaEmitter.appendOnlyFunctionSQL, logger: logger)
    }
}
