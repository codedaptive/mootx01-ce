import PersistenceKit

extension SQLiteStorage {
    public func readSnapshot<T: Sendable>(
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let caching = rowStore as? CachingRowStore
        return try await backend.runReadSnapshot { txn in
            try await block(caching?.transactionView(of: txn) ?? txn)
        }
    }
}
