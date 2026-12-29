// InMemoryStorage+Transaction.swift
//
// `Storage.transaction` on InMemoryStorage.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStorage {
    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        // The block mutates the LIVE state actor directly, with a rollback
        // snapshot taken for the error path only. The snapshot is restored only on
        // error.
        //
        // WHY NOT run against a detached copy and replace-on-commit: a blind
        // replace(with:) of a copy taken at BEGIN silently drops any bare
        // (non-transactional) write that commits to the live actor between the
        // snapshot and the replace, because the replace overwrites the whole state.
        // Bare writes such as queue sends must survive a concurrent transaction, so
        // the block mutates the live actor and never replaces it. Mutating live state
        // also keeps concurrent inserts, since both paths target the one actor.
        //
        //
        // Isolation, notification buffering and nesting:
        // see `withInMemoryTransaction`, shared with the dataset store's
        // `appendRows`, which is the same snapshot-and-restore unit.
        //
        // Decorators (PERSISTENCEKIT_SPEC B-2a): when the public row store is a
        // `CachingRowStore`, the block receives its transaction view over the
        // transaction's own row store, and every present cache entry is evicted
        // when the block ends, committed or rolled back.
        let caching = rowStore as? CachingRowStore
        do {
            let result = try await withInMemoryTransaction(stateActor) {
                let txn = InMemoryTransaction(stateActor: stateActor)
                return try await block(caching?.transactionView(of: txn) ?? txn)
            }
            await caching?.invalidateAllPresent()
            return result
        } catch {
            await caching?.invalidateAllPresent()
            throw error
        }
    }
}
