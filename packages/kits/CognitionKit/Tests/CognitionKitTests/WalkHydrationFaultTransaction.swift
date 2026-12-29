// WalkHydrationFaultTransaction.swift
//
// The transaction WalkHydrationFaultingStorage hands a transaction block.

import Foundation
import PersistenceKit

/// A transaction whose row store is the fault decorator over the base
/// transaction's; the blob and audit handles are the base's own.
struct WalkHydrationFaultTransaction: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog

    init(rowStore: any RowStore, base: any StorageTransaction) {
        self.rowStore = rowStore
        self.blobStore = base.blobStore
        self.auditLog = base.auditLog
    }
}
