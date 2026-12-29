// SQLiteStorage+Transactions.swift
//
// SQLiteStorage's transaction, bulk-write and deferred-checkpoint brackets.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteStorage {
    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        // Decorators (PERSISTENCEKIT_SPEC B-2a): when the public row store is a
        // `CachingRowStore`, the block receives its transaction view over the
        // transaction's own row store, and every present cache entry is evicted
        // when the block ends, committed or rolled back: a read from another
        // task on this connection can see the open transaction's rows.
        let caching = rowStore as? CachingRowStore
        do {
            let result = try await backend.runTransaction(isolation: isolation) { txn in
                try await block(caching?.transactionView(of: txn) ?? txn)
            }
            await caching?.invalidateAllPresent()
            return result
        } catch {
            await caching?.invalidateAllPresent()
            throw error
        }
    }

    /// The durable bulk-write bracket: `withBulkWrites(options: .durable, body)`
    /// (SQLiteStorage+BulkWriteOptions.swift).
    public func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await withBulkWrites(options: .durable, body)
    }

    /// Defer WAL checkpoints to `walPages` for `body` (see
    /// `Storage.withDeferredCheckpoints`). The threshold is restored however
    /// `body` ends.
    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await backend.enterDeferredCheckpoints(walPages: walPages)
        let result: T
        do {
            result = try await body()
        } catch {
            _ = try? await backend.exitDeferredCheckpoints()
            throw error
        }
        try await backend.exitDeferredCheckpoints()
        return result
    }
}
