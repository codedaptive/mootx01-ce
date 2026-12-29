// PostgreSQLTransaction.swift
//
// The PostgreSQL StorageTransaction.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

// MARK: - Transaction

final class PostgreSQLTransaction: StorageTransaction, Sendable {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog
    /// The transaction's B-2c state, shared with its three stores.
    let state: PostgreSQLTransactionState
    let context: PostgreSQLTransactionContext

    init(connection: PostgresConnection, backend: PostgreSQLBackend) {
        let ctx = PostgreSQLTransactionContext(connection: connection, backend: backend)
        self.context = ctx
        self.state = ctx.state
        self.rowStore = PostgreSQLRowStore(backend: backend, txn: ctx)
        self.blobStore = PostgreSQLBlobStore(backend: backend, txn: ctx)
        self.auditLog = PostgreSQLAuditLog(backend: backend, txn: ctx)
    }
}
