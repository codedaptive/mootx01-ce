// SQLiteBackend+OneStepTransaction.swift
//
// The backend's one-step transaction.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - One-step transaction

    /// Run `body` as one transaction inside a single actor step.
    ///
    /// `body` is synchronous, so nothing else runs on this actor between the
    /// BEGIN and the COMMIT: no other task's write can join it, and no
    /// transaction can open in the middle. Callers reach this through
    /// `gatedWrite`, which holds them while another task's `runTransaction` is
    /// open. When the current task's own `runTransaction` is open (the only
    /// transaction `gatedWrite` lets a caller reach), `body` runs in a
    /// SAVEPOINT inside it: a failure undoes `body`'s rows and notifications
    /// only, and the outer transaction decides the rest. This is the nesting
    /// a SAVEPOINT inside an open bracket.
    package func inOneStepTransaction<R>(_ body: () throws -> R) throws -> R {
        if inTransaction {
            let mark = pendingNotifications.count
            // Migration and replay publish declarations only after this level
            // succeeds. Keep a registry boundary for any writes the body makes,
            // so rolling this level back preserves earlier outer writes.
            let registryMark = pendingTableRegistryChanges.count
            try connection.exec("SAVEPOINT one_step")
            do {
                let result = try body()
                try connection.exec("RELEASE SAVEPOINT one_step")
                return result
            } catch {
                pendingNotifications.removeSubrange(mark...)
                do {
                    try connection.exec("ROLLBACK TO SAVEPOINT one_step")
                } catch {
                    // The level's rows may still be in the transaction. Do not
                    // RELEASE them into it: poison the transaction so its owner
                    // cannot commit them (see `transactionPoisoned`).
                    transactionPoisoned = true
                    throw error
                }
                undoTableRegistryChanges(since: registryMark)
                try? connection.exec("RELEASE SAVEPOINT one_step")
                throw error
            }
        }
        try connection.exec("BEGIN IMMEDIATE")
        inTransaction = true
        do {
            let result = try body()
            // `body` is synchronous and runs no other caller's code, but a
            // statement it swallowed may still have ended the transaction (B-2c).
            try ensureTransactionOpen(before: "COMMIT")
            try connection.exec("COMMIT")
            inTransaction = false
            pendingTableRegistryChanges.removeAll()
            deliverCommitted()
            return result
        } catch {
            try? connection.exec("ROLLBACK")
            inTransaction = false
            transactionEnded = false
            undoTableRegistryChanges()
            pendingNotifications.removeAll()
            throw error
        }
    }
}
