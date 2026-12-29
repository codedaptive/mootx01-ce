// SQLiteConnection+Setup.swift
//
// The deferred setup, the no-checkpoint-on-close switch and the setup pragmas.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    /// The setup an existing-file open (`init(existingFileAt:busyTimeout:)`)
    /// defers, run when the storage is activated. Refuses with `backendError`, before
    /// changing anything, when the connection is read-only at the OS level
    /// (`sqlite3_db_readonly`, e.g. a file of mode 0444 opened read-write). Then, in
    /// order: `PRAGMA query_only = 0`, `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` cleared,
    /// Data Protection and the 0600 lock (`protectEstateFiles(at:)`), and the setup
    /// pragmas (`applySetupPragmas()`) in the order `init` runs them. Afterwards the
    /// connection is configured exactly as one `init` opened.
    func runDeferredSetup() throws {
        guard let handle else { throw StorageError.backendError(underlying: "connection closed") }
        guard sqlite3_db_readonly(handle, "main") != 1 else {
            throw StorageError.backendError(
                underlying: "activate: \(url.lastPathComponent) is open read-only (the file or its directory is not writable); "
                    + "the deferred setup needs a writable estate")
        }
        try exec("PRAGMA query_only = 0;")
        try setNoCheckpointOnClose(false)
        Self.protectEstateFiles(at: url)
        try applySetupPragmas()
    }

    /// Set (`true`) or clear `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` on the open connection.
    /// Throws `backendError` when the connection is closed or SQLite refuses.
    func setNoCheckpointOnClose(_ on: Bool) throws {
        guard let handle else { throw StorageError.backendError(underlying: "connection closed") }
        let rc = persistencekit_sqlite_set_no_ckpt_on_close(handle, on ? 1 : 0)
        guard rc == SQLITE_OK else {
            throw StorageError.backendError(
                underlying: "setting no-checkpoint-on-close failed: \(String(cString: sqlite3_errstr(rc))); rc=\(rc)")
        }
    }

    func applySetupPragmas() throws {
        try applyWALJournalMode()
        try applyConnectionPragmas()
    }
}
