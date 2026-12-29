// CachingTransactionView.swift
//
// The StorageTransaction a caching storage hands a transaction block.

import Foundation

/// The `StorageTransaction` a block receives from a caching storage: the
/// caching view of the transaction's row store, and its own blob and audit
/// handles. See `CachingRowStore.transactionView(of:)`.
struct CachingTransactionView: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog
}
