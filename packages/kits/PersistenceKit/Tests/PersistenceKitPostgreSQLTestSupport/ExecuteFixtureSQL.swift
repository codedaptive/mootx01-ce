import PersistenceKitPostgreSQL

extension PostgreSQLStorage {
    package func executeFixtureSQL(_ statements: [String]) async throws {
        let connection = try await backend.acquireOpenLock()
        do {
            for sql in statements { try await connection.executeSimple(sql, logger: backend.logger) }
        } catch {
            await backend.releaseOpenLock(connection)
            throw error
        }
        await backend.releaseOpenLock(connection)
    }
}
