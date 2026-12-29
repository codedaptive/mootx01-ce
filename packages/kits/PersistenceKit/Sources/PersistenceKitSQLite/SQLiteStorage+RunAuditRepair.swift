import PersistenceKit

extension SQLiteStorage {
    package func runAuditRepair<T: Sendable>(
        _ body: @escaping @Sendable (isolated SQLiteBackend) throws -> T
    ) async throws -> T? {
        try await backend.gatedWrite { backend in
            try backend.inOneStepTransaction {
                guard try backend.currentSchemaVersion(kitID: StorageLayoutLedger.kitID) < StorageLayoutLedger.version else { return nil }
                return try body(backend)
            }
        }
    }
}
