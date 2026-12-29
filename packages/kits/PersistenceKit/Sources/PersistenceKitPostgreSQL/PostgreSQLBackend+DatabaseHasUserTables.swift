@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    func databaseHasUserTables() async throws -> Bool {
        let conn = try await pool.acquire()
        do {
            let hasUserTables = try await databaseHasUserTables(connection: conn)
            await pool.release(conn)
            return hasUserTables
        } catch {
            await pool.release(conn)
            throw error
        }
    }

    private func databaseHasUserTables(connection conn: PostgresConnection) async throws -> Bool {
        let rows = try await conn.executeParameterized("""
            SELECT EXISTS (
                SELECT 1 FROM pg_catalog.pg_class c
                JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
                WHERE c.relkind IN ('r', 'p', 'f')
                  AND n.nspname NOT IN ('pg_catalog', 'information_schema')
                  AND n.nspname !~ '^pg_(toast|temp)'
            ) AS has_user_tables
            """, bindings: [], logger: logger)
        var hasUserTables = false
        for try await row in rows {
            hasUserTables = try row.makeRandomAccess()["has_user_tables"].decode(Bool.self, context: .default)
        }
        return hasUserTables
    }
}
