// SQLiteBackend+RunTransaction.swift
//
// The backend's runTransaction.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - Transaction

    func runTransaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: (any StorageTransaction) async throws -> T
    ) async throws -> T {
        // Concurrent transactions WAIT their turn rather than failing. The
        // actor suspends inside `block` (it is async), so a second caller can
        // interleave at that suspension and land here while the gate is held
        // — that is ordinary contention between background workers
        // (reindex's Merkle rollup vs. a dream cycle vs. a live capture), not
        // a programming error. The wait has no time limit: a holder that is
        // still working is making progress, and refusing its waiters after a
        // fixed interval failed a bulk import behind a busy encode drain. The
        // gate is FIFO (`acquireGate`), so a waiter cannot be starved.
        // A TRUE nested transaction (a block re-entering runTransaction on its
        // own backend, which would wait on itself forever) is recognised by
        // the task-local scope and fails loudly at once.
        //
        // Plain writes from other tasks do not get this far: `gatedWrite`
        // holds them until this transaction ends. The block runs with this
        // transaction's id pushed on `TransactionOwnership.owned`, which is
        // what lets the block's own writes through, whichever handle they use.
        //
        // The admission check runs once the gate is held, in BEGIN's actor
        // segment with no await between them: a bulk-write close that ran
        // while this task waited for the gate may have left a synchronous
        // restore pending, and the check retries it or refuses before BEGIN.
        try refuseNestedTransaction(operation: "transaction")
        let enteredAt = ContinuousClock.now
        try await acquireGate()
        let heldFrom = ContinuousClock.now
        let begin: String
        switch isolation {
        case .readCommitted, .repeatableRead, .serializable:
            begin = openPhase == .frozenActivated ? "BEGIN DEFERRED" : "BEGIN IMMEDIATE"
        }
        do {
            try refuseTransactionBeforeActivation(operation: "transaction")
            try connection.exec(begin)
        } catch {
            releaseGate()
            throw error
        }
        inTransaction = true
        let owner = UUID()
        transactionOwner = owner
        let txn = SQLiteTransaction(backend: self)
        let scope = TransactionScope(backend: ObjectIdentifier(self))
        defer { scope.close() }
        do {
            let result = try await Self.$currentScope.withValue(scope) {
                try await TransactionOwnership.$owned.withValue(TransactionOwnership.owned + [owner]) {
                    try await block(txn)
                }
            }
            if transactionPoisoned {
                throw StorageError.transactionConflict(
                    detail: "a nested level could not be rolled back; the transaction rolls back as a whole")
            }
            // A transaction that ended underneath the block is not committed:
            // the block's writes after the failure were refused, and COMMIT
            // would fail on a connection with no transaction (B-2c).
            try ensureTransactionOpen(before: "COMMIT")
            try connection.exec("COMMIT")
            inTransaction = false
            pendingTableRegistryChanges.removeAll()
            // The transaction is on disk: deliver its buffered row and blob
            // notifications, in write order, before the held writes run (their
            // own notifications follow these).
            deliverCommitted()
            transactionObserver?(heldFrom - enteredAt, ContinuousClock.now - heldFrom)
            // The held writes run before the gate passes on, so the next
            // transaction in the queue begins after them.
            releaseTransactionOwner()
            releaseGate()
            return result
        } catch {
            // A transaction that ended underneath the block is already rolled
            // back; this ROLLBACK then fails and is ignored.
            try? connection.exec("ROLLBACK")
            inTransaction = false
            transactionPoisoned = false
            transactionEnded = false
            undoTableRegistryChanges()
            // Rolled-back writes must not reach observers or replication.
            pendingNotifications.removeAll()
            transactionObserver?(heldFrom - enteredAt, ContinuousClock.now - heldFrom)
            releaseTransactionOwner()
            releaseGate()
            throw error
        }
    }
}
