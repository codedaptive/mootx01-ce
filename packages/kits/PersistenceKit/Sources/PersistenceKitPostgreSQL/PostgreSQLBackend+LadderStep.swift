import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    package func ladderStep(connection conn: PostgresConnection, _ body: () async throws -> Void) async throws {
        try await conn.executeSimple("BEGIN", logger: logger)
        do {
            try await body()
            try await conn.executeSimple("COMMIT", logger: logger)
        } catch let failure {
            do {
                try await conn.executeSimple("ROLLBACK", logger: logger)
            } catch {
                await pool.discard(conn)
                throw PostgreSQLDiscardedConnection(underlying: failure)
            }
            throw failure
        }
    }
}
