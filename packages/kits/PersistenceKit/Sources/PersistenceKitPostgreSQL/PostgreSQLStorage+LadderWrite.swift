import PersistenceKit
@preconcurrency import PostgresNIO

extension PostgreSQLStorage {
    package func ladderWrite(_ body: @Sendable (PostgresConnection) async throws -> Void) async throws {
        let cache = rowStore as? CachingRowStore
        do {
            let conn = try await backend.acquireOpenLock()
            do {
                try await body(conn)
            } catch let discarded as PostgreSQLDiscardedConnection {
                throw discarded.underlying
            } catch {
                await backend.releaseOpenLock(conn)
                throw error
            }
            await backend.releaseOpenLock(conn)
            await cache?.invalidateAllPresent()
        } catch {
            await cache?.invalidateAllPresent()
            throw postgresRedacted(error, pool.secretForms)
        }
    }
}
