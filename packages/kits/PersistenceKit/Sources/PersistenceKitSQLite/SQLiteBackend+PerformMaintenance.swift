// SQLiteBackend+PerformMaintenance.swift
//
// The backend's maintenance pass.
// Over 150 lines: one function, performMaintenance.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// WAL checkpoint (TRUNCATE) + VACUUM with the four-phase contract
    /// declared on `StorageMaintenance`: quiescence check, disk-capacity
    /// preflight, per-phase progress, phase-boundary cancellation, and
    /// post-operation introspection.
    ///
    /// Runs entirely inside the backend actor: no row/blob operation can
    /// interleave, so the quiescence check (`inTransaction`) is authoritative
    /// for this process. Cross-process writers are excluded by the existing
    /// one-connection-per-estate exclusivity posture; a cross-process lock
    /// surfaces as a backend failure from VACUUM itself, never as corruption.
    ///
    /// An admitted storage that is not yet activated is refused with `StorageError.backendError`
    /// before the first phase: the pass checkpoints, swaps the file and reopens it
    /// in WAL (`SQLiteConnection.reopen()`).
    func performMaintenance(
        progress: (@Sendable (StorageMaintenanceProgress) -> Void)?,
        shouldCancel: (@Sendable () -> Bool)?
    ) throws -> StorageMaintenanceReport {
        try refuseWriteBeforeActivation(operation: "performMaintenance()")
        let started = Date()
        let totalPhases = StorageMaintenancePhase.allCases.count
        var completed = 0
        func enter(_ phase: StorageMaintenancePhase) throws {
            if shouldCancel?() == true {
                throw StorageMaintenanceError.cancelled(atPhase: phase)
            }
            progress?(StorageMaintenanceProgress(
                phase: phase, completedPhases: completed, totalPhases: totalPhases))
        }

        // Phase 1 — preflight: quiescence, baselines, disk capacity.
        try enter(.preflight)
        // Quiescent means no SQL transaction is open and nobody holds the
        // transaction gate (a granted transaction about to BEGIN, or an
        // inventory snapshot reading).
        guard !inTransaction, gate == .free else {
            throw StorageMaintenanceError.notQuiescent(
                reason: "a transaction is open on the estate connection")
        }
        let pageSize = try pragmaInt64("page_size")
        let pageCountBefore = try pragmaInt64("page_count")
        let freelistBefore = try pragmaInt64("freelist_count")
        let fileBefore = dbFileBytes()
        let walBefore = walFileBytes()
        // VACUUM rewrites the live pages into a temporary database before
        // swapping it in, so the volume needs at least the live-content size
        // free. The check is best-effort: when the volume capacity cannot be
        // read (nil), VACUUM proceeds and its own failure is still surfaced.
        let requiredBytes = (pageCountBefore - freelistBefore) * pageSize
        if let available = volumeAvailableBytes(), available < requiredBytes {
            throw StorageMaintenanceError.insufficientDiskCapacity(
                requiredBytes: requiredBytes, availableBytes: available)
        }
        completed = 1

        // Phase 2 — WAL checkpoint. TRUNCATE flushes every frame into the
        // main database file and truncates the WAL to zero bytes, so the
        // subsequent VACUUM operates on the complete committed state and the
        // WAL's disk footprint is released along with the freelist pages.
        try enter(.walCheckpoint)
        do {
            let stmt = try connection.prepare("PRAGMA wal_checkpoint(TRUNCATE)")
            defer { stmt.finalize() }
            _ = try stmt.step()
        } catch {
            throw StorageMaintenanceError.backendFailure(
                reason: "wal_checkpoint failed: \(error)")
        }
        completed = 2

        // Phase 3 — VACUUM INTO + atomic file swap. `VACUUM INTO 'path'` passes
        // a real file path to SQLite's internal ATTACH, bypassing the empty-string
        // sentinel that sqlite3RunVacuum uses for its temp file (sqlite3.c line
        // 166984). SQLCipher's SQLITE_HAS_CODEC pager hook fails on that sentinel
        // with SQLITE_CANTOPEN on encrypted estates; a real path succeeds because
        // sqlite3BtreeOpen handles it without the empty-path codec shortcut.
        // After VACUUM INTO completes, the connection is closed to release the
        // file lock, the compacted copy is atomically swapped in, and the
        // connection is reopened so Phase 4 PRAGMAs operate on the new file.
        try enter(.vacuum)
        let tempURL = connection.url
            .deletingLastPathComponent()
            .appendingPathComponent(".vacuum-\(UUID().uuidString).sqlite")
        defer {
            // Remove the compacted copy AND any journal siblings SQLite may
            // have left next to it on a failure path (a successful run leaves
            // none: the swap consumes the main file and the internal DETACH
            // cleans up the journal).
            for suffix in ["", "-wal", "-shm", "-journal"] {
                try? FileManager.default.removeItem(atPath: tempURL.path + suffix)
            }
        }
        // SQ-01: pre-create the destination as an empty owner-only file so the
        // compacted copy is never observable at SQLite's default creation mode
        // (0644 — world-readable, and plaintext on unencrypted estates).
        try Self.createOwnerOnlyVacuumDestination(at: tempURL)
        do {
            // Quote the path: estate directory names may legally contain
            // apostrophes (e.g. "alice's files"); the UUID segment is hex and
            // hyphens.
            try connection.exec("VACUUM INTO \(SQLQuoting.stringLiteral(tempURL.path))")
        } catch {
            throw StorageMaintenanceError.backendFailure(
                reason: "VACUUM failed: \(error)")
        }
        // Defence-in-depth: re-assert owner-only on the destination family.
        // The pre-created 0600 mode survives SQLite's open (POSIX open(2)
        // applies its mode argument only at creation) and journal/WAL siblings
        // are created by SQLite with the main database file's mode, so these
        // calls are expected no-ops — they exist to hold the owner-only
        // posture even if a future SQLite revision changes sibling-mode
        // inheritance. Best-effort: a missing sibling is the normal case.
        for suffix in ["", "-wal", "-shm", "-journal"] {
            try? FileManager.default.setAttributes(
                [.posixPermissions: 0o600], ofItemAtPath: tempURL.path + suffix)
        }
        connection.close()
        do {
            try FileManager.default.replaceItem(
                at: connection.url,
                withItemAt: tempURL,
                backupItemName: nil,
                options: .usingNewMetadataOnly,
                resultingItemURL: nil)
        } catch {
            // Original is intact; reopen the connection before surfacing the
            // error so subsequent storage calls do not receive "connection closed".
            // `try?` is deliberate: the swap failure is the error worth
            // surfacing here. reopen() also applies the symlink
            // refusal; if reopen throws — refusal included — the
            // connection stays closed and the condition surfaces on the next
            // storage call rather than masking the swap error.
            try? connection.reopen()
            throw StorageMaintenanceError.backendFailure(
                reason: "VACUUM file swap failed: \(error)")
        }
        try connection.reopen()
        completed = 3

        // Phase 4 — post-operation introspection. VACUUM itself commits
        // through the WAL in WAL mode, so a second TRUNCATE checkpoint runs
        // first — without it the rewritten pages would sit in a fresh WAL
        // file and the filesystem would not see the reclaim.
        try enter(.introspection)
        do {
            let stmt = try connection.prepare("PRAGMA wal_checkpoint(TRUNCATE)")
            defer { stmt.finalize() }
            _ = try stmt.step()
        } catch {
            throw StorageMaintenanceError.backendFailure(
                reason: "post-VACUUM wal_checkpoint failed: \(error)")
        }
        let pageCountAfter = try pragmaInt64("page_count")
        let freelistAfter = try pragmaInt64("freelist_count")
        let fileAfter = dbFileBytes()
        let walAfter = walFileBytes()
        let reclaimed = max(0, (fileBefore + walBefore) - (fileAfter + walAfter))
        return StorageMaintenanceReport(
            backend: "sqlite", performed: true, note: nil,
            pageSizeBytes: pageSize,
            pageCountBefore: pageCountBefore, pageCountAfter: pageCountAfter,
            freelistPagesBefore: freelistBefore, freelistPagesAfter: freelistAfter,
            fileSizeBytesBefore: fileBefore, fileSizeBytesAfter: fileAfter,
            walBytesBefore: walBefore, walBytesAfter: walAfter,
            reclaimedBytes: reclaimed,
            durationSeconds: Date().timeIntervalSince(started))
    }
}
