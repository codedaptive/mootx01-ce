// CommunitySourceEstateAccess+VerifyReadOnlyOpen.swift
// SourceEstateAccess.verifyReadOnlyOpen(destination:): read-only open, integrity check and identity of the copied estate.

import EstateEncryption
import Foundation
import SQLCipher
import MootDaemonProvider
import PersistenceKit
import PersistenceKitSQLite

extension CommunitySourceEstateAccess {

    /// Open the COPIED database at `destination` read-only, run
    /// `PRAGMA integrity_check`, and return its identity.
    ///
    /// The destination is NEVER opened with write access or `SQLITE_OPEN_CREATE`.
    /// If the file does not exist, throws `.sqliteError(SQLITE_CANTOPEN, ...)`.
    ///
    /// - Throws: `StorageError.sqliteInitializeFailed(rc:)` if SQLite's recorded
    ///   initialization failed, before anything opens (the routed form of
    ///   `EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(rc:)`);
    ///   any other error thrown by `SQLiteOpen.sqliteOpenV2` arrives as `StorageError.backendError(underlying:)`; non-OK return codes are handled locally as `CommunityDaemonError`;
    ///   `EstateEncryptionMigrator.MigrationError.cipherInactive(schema: "main")`
    ///   if a keyed open has no active cipher. Cipher-status read errors pass
    ///   through unchanged.
    public func verifyReadOnlyOpen(destination: URL) async throws -> CensusIdentity {
        // READONLY | no CREATE: fail if the file doesn't exist.
        let flags: Int32 = SQLITE_OPEN_READONLY | SQLITE_OPEN_FULLMUTEX
        var verifyHandle: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(destination.path, &verifyHandle, flags, nil)
        guard rc == SQLITE_OK, let h = verifyHandle else {
            let msg = verifyHandle.map { String(cString: sqlite3_errmsg($0)) } ?? "open failed"
            sqlite3_close(verifyHandle)
            throw CommunityDaemonError.sqliteError(rc, "read-only open of destination: \(msg)")
        }
        defer { sqlite3_close(h) }

        // Apply the encryption key on the read-only handle before any reads.
        if let keyBytes = keyBytes {
            let keyHex = keyBytes.map { String(format: "%02x", $0) }.joined()
            // Double-quoted PRAGMA value: why it does not depend on DQS is explained at openExclusive()'s key step.
            let keySql = "PRAGMA key = \"x'\(keyHex)'\";"
            let keyRc = sqlite3_exec(h, keySql, nil, nil, nil)
            if keyRc != SQLITE_OK {
                throw CommunityDaemonError.keyMismatch(destination)
            }
            try EstateEncryptionMigrator.requireCipherActive(h, schema: "main")
        }

        // integrity_check(1): ask SQLite to verify page checksums. The `(1)` limit
        // stops after the first error, which is enough for a fail/pass signal.
        // A non-OK sqlite3_exec result (not SQLITE_OK from the statement machinery)
        // indicates a driver-level failure, not a logical integrity failure.
        // For logical failures (e.g. "corruption detected at page N"), SQLite
        // returns SQLITE_OK from exec but surfaces the result in the callback;
        // we use a callback to capture the integrity_check output.
        var integrityOK = true
        let integrityRc = sqlite3_exec(
            h,
            "PRAGMA integrity_check(1);",
            { context, _, values, _ -> Int32 in
                // The callback is called once per result row. A clean database
                // returns one row: "ok". Any other value is a failure.
                guard let context, let vals = values, let first = vals[0] else {
                    return SQLITE_OK
                }
                let result = String(cString: first)
                if result != "ok" {
                    // Store the failure signal in the context pointer (reinterpreted
                    // as a Bool pointer that we control).
                    let ptr = context.assumingMemoryBound(to: Bool.self)
                    ptr.pointee = false
                }
                return SQLITE_OK
            },
            &integrityOK,
            nil
        )
        if integrityRc != SQLITE_OK {
            let msg = String(cString: sqlite3_errmsg(h))
            throw CommunityDaemonError.sqliteError(integrityRc, "integrity_check exec: \(msg)")
        }
        guard integrityOK else {
            throw CommunityDaemonError.sqliteError(
                SQLITE_CORRUPT,
                "integrity_check reported corruption in destination copy"
            )
        }

        return try readIdentityFrom(h, url: destination)
    }
}
