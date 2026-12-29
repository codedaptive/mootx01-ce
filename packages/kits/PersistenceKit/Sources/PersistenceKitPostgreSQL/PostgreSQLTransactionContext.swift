// PostgreSQLTransactionContext.swift
//
// The connection and change buffer one PostgreSQL transaction's stores share.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging
import Synchronization

final class PostgreSQLTransactionContext: Sendable {
    let connection: PostgresConnection
    let backend: PostgreSQLBackend
    let state = PostgreSQLTransactionState()
    // The context is shared by row, blob and audit stores. Its buffer belongs
    // to this outer transaction, never to the backend actor or a pooled connection.
    private let changes = Mutex(PostgreSQLChangeBuffer())

    init(connection: PostgresConnection, backend: PostgreSQLBackend) {
        self.connection = connection
        self.backend = backend
    }

    func record(_ change: PostgreSQLPendingChange) {
        changes.withLock { $0.record(change) }
    }

    func deliverCommitted() {
        let committed = changes.withLock { $0.drain() }
        for change in committed { backend.observerRegistry.deliver(change) }
    }

    func discardChanges() {
        changes.withLock { $0.discard() }
    }

    /// Run one store operation on the transaction's connection under the
    /// B-2c state: refused when an earlier statement failed, and marking the
    /// transaction when a statement inside it fails.
    func run<T>(_ body: (PostgresConnection) async throws -> T) async throws -> T {
        try await state.run { try await body(connection) }
    }
}
