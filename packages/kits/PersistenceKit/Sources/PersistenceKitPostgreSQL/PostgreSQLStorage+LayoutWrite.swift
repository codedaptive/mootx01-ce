import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLStorage {
    package func layoutWrite<T: Sendable>(
        _ body: @Sendable (PostgresConnection) async throws -> T
    ) async throws -> T {
        let cache = rowStore as? CachingRowStore
        do {
            let value = try await lockedTransaction(body)
            await cache?.invalidateAllPresent()
            return value
        } catch {
            await cache?.invalidateAllPresent()
            throw postgresRedacted(error, pool.secretForms)
        }
    }

    private func lockedTransaction<T: Sendable>(
        _ body: @Sendable (PostgresConnection) async throws -> T
    ) async throws -> T {
        let conn = try await backend.acquireOpenLock()
        do {
            try await conn.executeSimple("BEGIN", logger: backend.logger)
            let value = try await body(conn)
            try await conn.executeSimple("COMMIT", logger: backend.logger)
            await backend.releaseOpenLock(conn)
            return value
        } catch {
            do {
                try await conn.executeSimple("ROLLBACK", logger: backend.logger)
                await backend.releaseOpenLock(conn)
            } catch {
                await backend.pool.discard(conn)
            }
            throw error
        }
    }
}
