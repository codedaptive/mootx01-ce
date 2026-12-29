import PersistenceKit

extension SQLiteStorage {
    package func layoutWrite<T: Sendable>(
        _ body: @escaping @Sendable (isolated SQLiteBackend) throws -> T
    ) async throws -> T {
        try await ladderWrite { backend in try backend.inOneStepTransaction { try body(backend) } }
    }
}
