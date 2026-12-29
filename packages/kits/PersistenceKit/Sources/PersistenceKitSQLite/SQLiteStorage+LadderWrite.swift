import PersistenceKit

extension SQLiteStorage {
    package func ladderWrite<T: Sendable>(
        _ body: @escaping @Sendable (isolated SQLiteBackend) throws -> T
    ) async throws -> T {
        let cache = rowStore as? CachingRowStore
        do {
            let value = try await backend.gatedWrite(body)
            await cache?.invalidateAllPresent()
            return value
        } catch {
            await cache?.invalidateAllPresent()
            throw error
        }
    }
}
