// SQLiteBackend+ForeignWriteGate.swift
//
// The backend's foreign-write gate: writes held behind another task's transaction,
// and the checks that the open transaction has not ended.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - Foreign-write gate

    /// Run one row, audit or blob write, unless another task's transaction
    /// is open.
    ///
    /// The check and the write run in one actor segment with no await
    /// between them, so no transaction can begin in between. A waiting write
    /// is run by `releaseTransactionOwner` in the same synchronous segment as
    /// the COMMIT or ROLLBACK, so no other transaction can start first.
    package func gatedWrite<R: Sendable>(
        _ write: @escaping @Sendable (isolated SQLiteBackend) throws -> R
    ) async throws -> R {
        try await afterForeignTransaction { backend in try backend.runWrite(write) }
    }

    func afterForeignTransaction<R: Sendable>(
        _ work: @escaping @Sendable (isolated SQLiteBackend) throws -> R
    ) async throws -> R {
        guard let owner = transactionOwner, !TransactionOwnership.owned.contains(owner) else {
            return try work(self)
        }
        return try await withCheckedThrowingContinuation { continuation in
            waitingWrites.append { backend in
                continuation.resume(with: Result { try work(backend) })
            }
            reportStallsWhileHeld(owner: owner)
        }
    }

    /// Run one admitted write with the autocommit check (PERSISTENCEKIT_SPEC
    /// B-2c) around it.
    ///
    /// Inside an open transaction: a transaction that already ended underneath
    /// its block refuses the write. After the write fails, if the connection is
    /// now in autocommit mode, SQLite rolled the whole transaction back with
    /// the failed statement; the transaction is marked ended and the write
    /// fails with `transactionEnded` instead of the raw error, so a block that
    /// catches it still cannot commit anything after it. Outside a transaction
    /// the write runs as before (a one-step transaction inside it closes itself).
    ///
    /// On an admitted storage that is not yet activated every gated write (row,
    /// blob, audit, dataset, schema DDL, shard merge) is refused first, before the
    /// connection is touched (`refuseWriteBeforeActivation(operation:)`).
    private func runWrite<R>(_ write: (isolated SQLiteBackend) throws -> R) throws -> R {
        try refuseWriteBeforeActivation(operation: "a write")
        if inTransaction { try ensureTransactionOpen(before: "write") }
        do {
            // The seam stands in for the write's own statement failing.
            try failIfDiskFullInjected()
            let result = try write(self)
            // A write that succeeded while a statement inside it ended the
            // transaction (a tolerated failure): the block cannot commit.
            try failIfTransactionEndedByStatement()
            return result
        } catch {
            if inTransaction, connection.isAutocommit {
                transactionEnded = true
                throw StorageError.transactionEnded(
                    detail: "the transaction ended underneath its block after a failed statement: \(error)")
            }
            throw error
        }
    }

    /// Fail with `transactionEnded` when the open transaction is gone: marked
    /// ended by an earlier failed write, or found in autocommit mode now (a
    /// statement inside the block failed and SQLite rolled back the
    /// transaction, and the block caught the error). `step` names the
    /// operation refused: a write, or the COMMIT.
    func ensureTransactionOpen(before step: String) throws {
        guard transactionEnded || connection.isAutocommit else { return }
        transactionEnded = true
        throw StorageError.transactionEnded(
            detail: "\(step) refused: the transaction ended underneath its block after a failed statement")
    }

    /// Fail with `transactionEnded` when a transaction is open by the backend's
    /// account but the connection is in autocommit mode: a statement ended
    /// the transaction underneath its block (B-2c).
    /// The upsert calls it before its mutating statement, which would
    /// otherwise commit on its own; `runWrite` calls it after every successful
    /// write as a backstop, where it turns a write that already committed on
    /// its own into an error so the block cannot commit anything further.
    func failIfTransactionEndedByStatement() throws {
        guard inTransaction, connection.isAutocommit else { return }
        transactionEnded = true
        throw StorageError.transactionEnded(
            detail: "a tolerated statement ended the transaction underneath its block")
    }
}
