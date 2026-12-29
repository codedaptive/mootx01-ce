// SQLiteConnection+Lifecycle.swift
//
// Closing and reopening the connection.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    func close() {
        // Destroy cached statements BEFORE closing: sqlite3_close_v2 defers the
        // real close while statements remain, leaving a zombie connection.
        for (_, stmt) in statementCache { stmt.destroy() }
        statementCache.removeAll()
        if let handle {
            sqlite3_close_v2(handle)
        }
        handle = nil
    }

    /// Reopen the connection after VACUUM INTO + atomic file swap.
    ///
    /// Mirrors `init` exactly (`createDirectory` skipped — the parent
    /// directory is already established). Re-applies the symlink
    /// refusal (SQ-01: a symlink swapped in between close and reopen must be
    /// refused, not followed — the VI-01 swap/reopen machinery made this path
    /// more reachable), the pre-encryption orphan refusal (R-93: an estate whose
    /// `url` is absent or a zero-length regular file, with its `.pre-encryption`
    /// aside present, is refused before the open, so the reopen cannot create or
    /// open an empty estate beside the aside), the busy timeout through the C API
    /// (a failure closes the connection and throws `backendError`), `PRAGMA key`
    /// for full-database encrypted estates, Data Protection, the 0600 permissions
    /// lock, and all setup PRAGMAs. Immediately after re-keying, an inactive
    /// cipher or failed cipher-status query closes the connection and throws
    /// `backendError` before any setup statement runs. A failed process
    /// initialisation throws `StorageError.sqliteInitializeFailed(rc:)` and
    /// leaves the connection closed.
    func reopen() throws {
        close() // idempotent: no-op when handle is already nil

        // The reopen path runs the same shared symlink guard as `init`,
        // so every open path — including any added later — inherits it.
        try Self.refuseSymlink(at: url, operation: "reopen")

        // The orphan refusal runs before the open below. A refusal throws with
        // the handle still nil, so the connection stays closed (R-93).
        try Self.refusePreEncryptionOrphan(at: url)

        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX
        guard let newHandle = try Self.openHandle(
            path: url.path, flags: flags, failurePrefix: "reopen", fallbackMessage: "reopen failed")
        else {
            throw StorageError.backendError(underlying: "reopen: reopen failed")
        }
        handle = newHandle

        do {
            try Self.setBusyTimeout(busyTimeout, on: newHandle)
        } catch {
            close()
            throw error
        }

        // Re-apply PRAGMA key for full-database (Mode 3) estates. Must be the
        // first statement on the connection, matching the order in init. A
        // failure closes the connection before it throws.
        if let keyLiteral {
            do {
                try Self.applyKey(keyLiteral, to: newHandle, failurePrefix: "reopen: ")
            } catch {
                close()
                throw error
            }
        }

        // Since SQ-01 the swapped-in file already arrives 0600 — the VACUUM
        // destination is pre-created owner-only and the swap's
        // .usingNewMetadataOnly carries that mode onto the estate path — so
        // for the main file the 0600 lock is defence-in-depth; it also covers
        // WAL/SHM sidecars recreated on this fresh connection.
        Self.protectEstateFiles(at: url)
        try applySetupPragmas()
    }
}
