// SQLiteConnection+ReopenAfterGeometrySwap.swift
//
// Reopens a connection after the geometry-normalization file swap.

import Foundation
import SQLCipher
import PersistenceKit

// MARK: - SQLiteConnection: reopen after geometry swap

extension SQLiteConnection {

    /// Reopen the connection after the geometry-normalization atomic file swap.
    ///
    /// Precondition: `close()` has been called (handle == nil). The file at
    /// `url` is the freshly-renamed normalized sibling.
    ///
    /// The pre-encryption orphan refusal (R-93, ESTATEENCRYPTION_SPEC § 4.1) runs
    /// before `SQLiteOpen.sqliteOpenV2`. If it refuses, this throws with the handle still
    /// nil, so nothing is opened or created at `url`. A failed process
    /// initialisation throws `StorageError.sqliteInitializeFailed(rc:)` with
    /// the handle still nil.
    ///
    /// Runs the open steps `init` shares (`openHandle`, the busy timeout through
    /// `setBusyTimeout`, whose failure closes the connection and throws, then
    /// `protectEstateFiles(at:)` and `applySetupPragmas()`) without the symlink guard (the file was just
    /// created by us) and without the keyHex PRAGMA (geometry normalization only
    /// runs on plaintext estates).
    func reopenAfterGeometrySwap() throws {
        precondition(handle == nil, "reopenAfterGeometrySwap: connection must be closed first")

        // R-93: refuse an orphaned estate (`<url>.pre-encryption` present, `url` absent
        // or a zero-length regular file) before the open below creates or opens a file
        // at `url`. The handle is still nil, so a refusal leaves the connection closed.
        try Self.refusePreEncryptionOrphan(at: url)

        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX
        guard let newHandle = try Self.openHandle(
            path: url.path, flags: flags, failurePrefix: "geometry reopen", fallbackMessage: "reopen failed")
        else {
            throw StorageError.backendError(underlying: "geometry reopen: reopen failed")
        }
        handle = newHandle
        do {
            try Self.setBusyTimeout(busyTimeout, on: newHandle)
        } catch {
            close()
            throw error
        }

        // Data Protection (completeUntilFirstUserAuthentication) and 0600 on the
        // normalized file and its sidecars, then the setup pragmas, as in init.
        Self.protectEstateFiles(at: url)
        try applySetupPragmas()
    }
}
