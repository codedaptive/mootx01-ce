// DecoratedTransaction.swift
//
// Test-support: the `StorageTransaction` a test double's `transaction` hands
// its block when the double decorates the block's handles. A decorator wraps
// the transaction's own handles, as it wraps the storage's
// (PERSISTENCEKIT_SPEC B-2a), so a fault or hold a double puts on
// `storage.rowStore` also applies to the writes a kit makes inside a block.

import PersistenceKit

/// A transaction whose handles are given explicitly; see the file header.
public struct DecoratedTransaction: StorageTransaction {
    public let rowStore: any RowStore
    public let blobStore: any BlobStore
    public let auditLog: any AuditLog

    /// `rowStore` is the double's decorator over `base.rowStore`; the blob and
    /// audit handles are `base`'s own.
    public init(rowStore: any RowStore, base: any StorageTransaction) {
        self.rowStore = rowStore
        self.blobStore = base.blobStore
        self.auditLog = base.auditLog
    }
}
