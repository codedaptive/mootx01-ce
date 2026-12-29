// SQLiteConnection+Key.swift
//
// Keying a connection: the existing-file key and the shared PRAGMA key step.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    /// Keys a connection from `init(existingFileAt:busyTimeout:)` with the
    /// whole-file key `keyHex` (64 hex characters), as its first SQL: `PRAGMA key`
    /// and the cipher check (`applyKey`). `nil` or empty leaves it unkeyed. The
    /// literal is kept for `reopen()`. A key that is not 64 hex characters is
    /// refused with `invalidConfiguration`; a failed key or cipher check throws
    /// `backendError` and the caller closes the connection.
    func applyExistingFileKey(keyHex: String?) throws {
        guard let handle else { throw StorageError.backendError(underlying: "connection closed") }
        guard let literal = try SQLCipherRawKey.literal(forKeyHex: keyHex) else { return }
        try Self.applyKey(literal, to: handle, failurePrefix: "")
        keyLiteral = literal
    }

    /// Key `handle` with `keyLiteral` (`"x'<hex>'"`), then require an active cipher
    /// on `main`. `PRAGMA key = "x'<hex>'"` uses the 32 raw bytes directly as the
    /// cipher key (no passphrase KDF — the key is already full-entropy). The PRAGMA
    /// runs directly instead of through `exec()` so that a failure does not leak the
    /// hex key material in the error message (exec interpolates the SQL into
    /// StorageError). A failed PRAGMA throws `backendError` reading
    /// `"<failurePrefix>PRAGMA key failed: <msg>; rc=<rc> extended=<ext>"`; an
    /// inactive cipher or failed status query throws `backendError` with the
    /// check's own description. The caller closes the handle on failure.
    static func applyKey(_ keyLiteral: String, to handle: OpaquePointer, failurePrefix: String) throws {
        let keySql = "PRAGMA key = \(keyLiteral);"
        var keyErrMsg: UnsafeMutablePointer<CChar>? = nil
        let keyRc = sqlite3_exec(handle, keySql, nil, nil, &keyErrMsg)
        if keyRc != SQLITE_OK {
            let msg = keyErrMsg.map { String(cString: $0) } ?? String(cString: sqlite3_errmsg(handle))
            let rc = sqlite3_errcode(handle)
            let extended = sqlite3_extended_errcode(handle)
            if let keyErrMsg { sqlite3_free(keyErrMsg) }
            throw StorageError.backendError(underlying: "\(failurePrefix)PRAGMA key failed: \(msg); rc=\(rc) extended=\(extended)")
        }
        do {
            try EstateEncryptionMigrator.requireCipherActive(handle, schema: "main")
        } catch {
            throw StorageError.backendError(underlying: String(describing: error))
        }
    }
}
