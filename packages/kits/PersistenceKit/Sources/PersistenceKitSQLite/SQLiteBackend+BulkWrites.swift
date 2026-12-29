// SQLiteBackend+BulkWrites.swift
//
// The backend's bulk-write and deferred-checkpoint brackets.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Open a durable bulk-write bracket: the outermost one sets the
    /// connection's automatic checkpoint to the bulk bound
    /// (`bulkCheckpointPages`), so the log is folded into the database file
    /// once per bound and restarted, never left to grow with the whole pass;
    /// `exitBulkWrites` truncates it. It runs at once, without waiting for
    /// another task's transaction, and sets no `PRAGMA synchronous` of its
    /// own (`enterBulkWrites(options:)` opts in). Its admission check refuses
    /// with `backendError` on an admitted storage not yet activated, and
    /// retries a pending synchronous restore, refusing when that fails.
    func enterBulkWrites() throws {
        try refuseWriteBeforeActivation(operation: "withBulkWrites")
        if bulkWriteDepth == 0 {
            try connection.exec("PRAGMA wal_autocheckpoint = \(bulkCheckpointPages);")
        }
        bulkWriteDepth += 1
    }

    /// The auto-checkpoint threshold while a bulk-write bracket is open: an
    /// enclosing deferred bracket's bound, else `bulkWriteWALPages`.
    private var bulkCheckpointPages: Int {
        deferredCheckpointDepth > 0 ? deferredCheckpointPages : SQLiteConnection.bulkWriteWALPages
    }

    /// The auto-checkpoint threshold once every bulk-write bracket is closed:
    /// the deferred one while a deferred bracket is open, else the default.
    private var restingCheckpointPages: Int {
        deferredCheckpointDepth > 0 ? deferredCheckpointPages : SQLiteConnection.walAutocheckpointPages
    }

    /// Open a deferred-checkpoint bracket: the outermost one raises the
    /// auto-checkpoint threshold to `walPages` (unless a bulk-write bracket,
    /// which keeps the bound it set, is open; its close applies it).
    /// Refused with `backendError` on an admitted storage not yet activated.
    func enterDeferredCheckpoints(walPages: Int) throws {
        try refuseWriteBeforeActivation(operation: "withDeferredCheckpoints")
        if deferredCheckpointDepth == 0 {
            deferredCheckpointPages = max(SQLiteConnection.walAutocheckpointPages, walPages)
            if bulkWriteDepth == 0 {
                try connection.exec("PRAGMA wal_autocheckpoint = \(deferredCheckpointPages);")
            }
        }
        deferredCheckpointDepth += 1
    }

    /// Close a deferred-checkpoint bracket: the outermost one restores the
    /// default threshold, so the next commit past it checkpoints what the
    /// bracket left in the WAL.
    func exitDeferredCheckpoints() throws {
        deferredCheckpointDepth -= 1
        guard deferredCheckpointDepth == 0, bulkWriteDepth == 0 else { return }
        try connection.exec("PRAGMA wal_autocheckpoint = \(SQLiteConnection.walAutocheckpointPages);")
    }

    /// Close a bulk-write bracket. The outermost one, durable or not, first
    /// clears `relaxedBulkBracketOpen` and restores the synchronous level an
    /// opted-in bracket saved (`closingSynchronousRestoreFailure`; a restore
    /// that fails stays pending and the next write's admission check retries
    /// it), then, whatever that restore did, restores the resting
    /// auto-checkpoint threshold (the default, or a deferred bracket's). Only
    /// when the restore succeeded (or nothing was saved) does it then run the
    /// pass's single `wal_checkpoint(TRUNCATE)`, at the restored level; that
    /// checkpoint also returns the (possibly multi-gigabyte) WAL file to zero
    /// bytes. A checkpoint that cannot complete because a reader holds the
    /// log reports "busy" through its result row rather than throwing; the
    /// next commit's automatic checkpoint then finishes the job. When the
    /// restore failed, the checkpoint is skipped (and not counted), since it
    /// would run at OFF outside any bracket, and the restore's error is thrown
    /// after the threshold step, also when that step fails. With
    /// `bodyFailure` (the bracket's body failed) the restore's error carries
    /// it appended, and a threshold or checkpoint error is dropped so the
    /// caller sees the body's.
    ///
    /// While another task's transaction is open, the whole close (the depth
    /// decrement included, since a later `enterBulkWrites` reads the depth)
    /// waits in `waitingWrites` like a plain write and runs after that
    /// transaction's COMMIT or ROLLBACK; its error comes back here. Inside
    /// the caller's own transaction the checkpoint runs at once and fails
    /// with "database table is locked".
    func exitBulkWrites(bodyFailure: (any Error)? = nil) async throws {
        try await afterForeignTransaction { backend in
            try backend.closeBulkWriteBracket(bodyFailure: bodyFailure)
        }
    }

    private func closeBulkWriteBracket(bodyFailure: (any Error)?) throws {
        bulkWriteDepth -= 1
        guard bulkWriteDepth == 0 else { return }
        relaxedBulkBracketOpen = false
        let restoreFailure = closingSynchronousRestoreFailure(bodyFailure: bodyFailure)
        do {
            try connection.exec("PRAGMA wal_autocheckpoint = \(restingCheckpointPages);")
            // Still at OFF outside any bracket: no checkpoint.
            if let restoreFailure { throw restoreFailure }
            let stmt = try connection.prepare("PRAGMA wal_checkpoint(TRUNCATE)")
            defer { stmt.finalize() }
            _ = try stmt.step()
            bulkWriteCheckpointCount += 1
        } catch {
            if restoreFailure == nil, bodyFailure != nil { return }
            throw restoreFailure ?? error
        }
    }
}
