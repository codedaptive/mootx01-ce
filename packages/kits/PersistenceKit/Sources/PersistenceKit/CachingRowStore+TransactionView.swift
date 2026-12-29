// CachingRowStore+TransactionView.swift
//
// The caching view of a transaction's row store.

import Foundation
import SubstrateTypes

extension CachingRowStore {
    // MARK: — Transaction view (PERSISTENCEKIT_SPEC B-2a)

    /// The handle a `Storage.transaction` block receives when the storage's
    /// public row store is this decorator.
    ///
    /// The view writes through `transaction`'s own row store, so every write
    /// is in the transaction on every backend (on PostgreSQL that is the
    /// transaction's connection). Writes evict the shared cache entries they
    /// touch, as this decorator's own writes do. Reads go to the transaction
    /// and bypass the cache (see `readsBypassCache`). Blob and audit handles
    /// are the transaction's own.
    ///
    /// The backend evicts every present entry when the block ends, on commit
    /// and on rollback (`invalidateAllPresent`): another reader may have
    /// cached a row the transaction changed while the block ran. A read still
    /// in flight at that moment does not admit its row afterwards (the
    /// eviction generation, see `CacheActor.generation`).
    public func transactionView(of transaction: any StorageTransaction) -> any StorageTransaction {
        CachingTransactionView(
            rowStore: CachingRowStore(backing: transaction.rowStore, sharing: self, readsBypassCache: true),
            blobStore: transaction.blobStore,
            auditLog: transaction.auditLog
        )
    }
}
