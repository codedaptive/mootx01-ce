// SQLiteBackend+BulkWriteDurability.swift
//
// The backend half of `BulkWriteOptions.relaxesDurability`: the entry of a
// bulk-write bracket with its options, the synchronous restore, and its retry.
// Contract: only an opted-in outermost bracket saves `PRAGMA synchronous`,
// sets it OFF and marks itself open (`relaxedBulkBracketOpen`); its outermost
// close clears the mark and restores the saved level. No write outside an
// open opted-in bracket runs at OFF: while a restore is pending (a saved
// level, no opted-in bracket open) every write's admission check retries it
// first and refuses the write with `backendError` when the retry fails; a
// close whose restore failed skips its TRUNCATE checkpoint; and while a
// restore is pending SQLite's checkpoint on close is off, so closing the
// connection (any way) runs no checkpoint at OFF. A
// durable or nested entry is `enterBulkWrites()`: no wait, and no PRAGMA
// synchronous unless a pending restore is retried.

import PersistenceKit

extension SQLiteBackend {

    /// Open a bulk-write bracket with `options`. An opt-in on a bracket that
    /// is not outermost is ignored without waiting. The opted-in outermost
    /// entry waits, as a plain write does, for another task's open
    /// transaction to end (SQLite refuses to change the safety level inside
    /// a transaction, and the connection is shared), then runs as one step.
    func enterBulkWrites(options: BulkWriteOptions) async throws {
        guard options.relaxesDurability, bulkWriteDepth == 0 else {
            try enterBulkWrites()
            return
        }
        try await afterForeignTransaction { backend in try backend.enterRelaxedBulkWrites() }
    }

    /// The admission check refuses before activation and retries a pending
    /// restore (refusing when it fails), both before any other PRAGMA, so the
    /// level read here is the true one. A bracket another task opened during
    /// the wait makes this one nested: the durable entry. Else save the level,
    /// set it OFF, mark the bracket open (so the nested threshold step's
    /// check does not retry the restore) and take the threshold step. A failed
    /// opted-in entry leaves depth and the threshold as they were, restores
    /// synchronous and clears the mark; a restore that fails there stays
    /// pending and the next write's check retries it. The threshold step's
    /// error is the one thrown. Inside the caller's own transaction the
    /// `PRAGMA synchronous = OFF` fails with `StorageError.backendError`.
    private func enterRelaxedBulkWrites() throws {
        try refuseWriteBeforeActivation(operation: "withBulkWrites")
        guard bulkWriteDepth == 0 else { return try enterBulkWrites() }
        let prior = try pragmaInt64("synchronous")
        try connection.exec("PRAGMA synchronous = OFF;")
        bulkWriteSynchronousPrior = prior
        relaxedBulkBracketOpen = true
        do {
            try enterBulkWrites()
        } catch {
            // A failed rollback restore stays pending; the next check retries it.
            try? restoreBulkWriteSynchronous()
            relaxedBulkBracketOpen = false
            throw error
        }
    }

    /// The admission checks' retry: while a restore is pending, restore the
    /// saved level before `operation` runs, or refuse `operation` with
    /// `backendError` naming the pending restore (the saved level stays, and
    /// nothing is written). With nothing saved it costs one field read.
    func retryPendingSynchronousRestore(operation: String) throws {
        guard bulkWriteSynchronousPrior != nil, !relaxedBulkBracketOpen else { return }
        do {
            try restoreBulkWriteSynchronous()
        } catch {
            throw StorageError.backendError(underlying: "\(operation): refused: the synchronous restore "
                + "after a relaxed bulk-write bracket is still pending: \(error)")
        }
    }

    /// The outermost close's restore, as the error the close reports: nil
    /// when it succeeded or nothing was saved; else `backendError` naming the
    /// restore, which stays pending, with `bodyFailure` appended when the
    /// bracket's body failed too.
    func closingSynchronousRestoreFailure(bodyFailure: (any Error)?) -> StorageError? {
        do {
            try restoreBulkWriteSynchronous()
            return nil
        } catch {
            let detail = "withBulkWrites: the synchronous restore failed and stays pending: \(error)"
            guard let bodyFailure else { return .backendError(underlying: detail) }
            return .backendError(underlying: detail + "; the body failed too: " + String(describing: bodyFailure))
        }
    }

    /// Before the connection closes: retry a pending restore once, so the
    /// close's own checkpoint can run at the restored level. When the retry
    /// fails the level stays pending and SQLite's checkpoint on close stays
    /// off (`restoreBulkWriteSynchronous`). Never throws: the close goes on.
    func settlePendingSynchronousRestoreBeforeClose() {
        guard bulkWriteSynchronousPrior != nil, !relaxedBulkBracketOpen else { return }
        try? restoreBulkWriteSynchronous()
    }

    /// Set the saved level back and clear it; on failure it stays saved,
    /// pending. Every restore attempt (close, entry rollback, retry) runs
    /// here. A failure sets `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE`, so however
    /// the connection closes (`close()`, deinit) it runs no checkpoint at
    /// OFF; a success clears it. A restore is never pending while the storage
    /// is admitted, so the clear cannot undo admission's own setting. Nothing
    /// is touched when no level is saved. The DEBUG seam
    /// (`SQLiteStorage.failNextSynchronousRestores(_:)`) fails it before the
    /// PRAGMA runs.
    private func restoreBulkWriteSynchronous() throws {
        guard let prior = bulkWriteSynchronousPrior else { return }
        do {
            #if DEBUG
            if synchronousRestoreFailuresInjected > 0 {
                synchronousRestoreFailuresInjected -= 1
                throw StorageError.backendError(underlying: "injected restore fault")
            }
            #endif
            try connection.exec("PRAGMA synchronous = \(prior);")
        } catch {
            // A refused setting leaves nothing more to do; the restore's error stands.
            try? connection.setNoCheckpointOnClose(true)
            throw error
        }
        bulkWriteSynchronousPrior = nil
        // A refused clear only skips a checkpoint on close at the restored level.
        try? connection.setNoCheckpointOnClose(false)
    }
}
