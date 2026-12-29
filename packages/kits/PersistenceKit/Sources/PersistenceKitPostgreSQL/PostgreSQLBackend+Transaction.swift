// PostgreSQLBackend+Transaction.swift
//
// PostgreSQLBackend transactions and the B-2c commit gate.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let conn = try await pool.acquire()
        let level: String
        switch isolation {
        case .readCommitted: level = "READ COMMITTED"
        case .repeatableRead: level = "REPEATABLE READ"
        case .serializable: level = "SERIALIZABLE"
        }
        let txn = PostgreSQLTransaction(connection: conn, backend: self)
        do {
            // BEGIN inside the do: a failed BEGIN still releases the
            // connection below.
            try await conn.executeSimple("BEGIN TRANSACTION ISOLATION LEVEL \(level)", logger: logger)
            let result = try await Self.runBlockThenGate(state: txn.state) { try await block(txn) }
            try await conn.executeSimple("COMMIT", logger: logger)
            txn.context.deliverCommitted()
            await pool.release(conn)
            return result
        } catch {
            txn.context.discardChanges()
            // After a failed BEGIN or COMMIT there is no open transaction and
            // ROLLBACK only warns. A ROLLBACK that fails leaves the connection
            // in an unknown state: discard it rather than recycle it.
            do {
                try await conn.executeSimple("ROLLBACK", logger: logger)
                await pool.release(conn)
            } catch {
                await pool.discard(conn)
            }
            throw error
        }
    }

    /// Run a transaction's block, then refuse its COMMIT when a statement in
    /// the block failed (PERSISTENCEKIT_SPEC B-2c on PostgreSQL). After a
    /// statement error the server has aborted the transaction, and a COMMIT
    /// would roll it back while reporting success; the refusal throws
    /// `transactionEnded`, so the caller ROLLBACKs and the block fails even
    /// when it caught the statement's error. A seam of its own so a unit test
    /// drives it without a server.
    static func runBlockThenGate<T>(
        state: PostgreSQLTransactionState,
        _ block: () async throws -> T
    ) async throws -> T {
        let result = try await block()
        try state.ensureOpen(before: "COMMIT")
        return result
    }
}
