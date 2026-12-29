// CommunitySourceEstateAccess+OpenExclusive.swift
// SourceEstateAccess.openExclusive(): quiesce the source estate under an exclusive lock (CORE-01: never creates the file).

import EstateEncryption
import Foundation
import MootProductIdentity
import OSLog
import SQLCipher
import MootDaemonProvider
import PersistenceKit
import PersistenceKitSQLite

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.SourceEstateAccess")

extension CommunitySourceEstateAccess {

    // MARK: - SourceEstateAccess

    /// Open the estate file EXCLUSIVELY — no other writer may hold the WAL lock.
    ///
    /// Uses `PRAGMA locking_mode=EXCLUSIVE` and a lightweight read to
    /// acquire the WAL write lock before returning. Once held, no other connection
    /// can acquire a write lock until `close` releases it.
    ///
    /// Does NOT pass `SQLITE_OPEN_CREATE` (CORE-01: an empty path is not
    /// permission to create a new estate). If the file does not exist, the open
    /// fails with `.sqliteError(SQLITE_CANTOPEN, ...)`.
    ///
    /// - Throws: `CommunityDaemonError.alreadyOpen` if called a second time
    ///   without an intervening `close`;
    ///   `StorageError.sqliteInitializeFailed(rc:)` if SQLite's recorded initialization failed, before
    ///   anything opens (the routed form of `EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(rc:)`);
    ///   any other error thrown by `SQLiteOpen.sqliteOpenV2` arrives as `StorageError.backendError(underlying:)`; non-OK return codes are handled locally as `CommunityDaemonError`;
    ///   `EstateEncryptionMigrator.MigrationError.cipherInactive(schema: "main")`
    ///   if a keyed open has no active cipher. Cipher-status read errors pass
    ///   through unchanged.
    public func openExclusive() async throws {
        guard handle == nil else {
            // The migration machine must call close before re-opening.
            throw CommunityDaemonError.alreadyOpen(estateURL)
        }

        // READWRITE only — no CREATE (CORE-01). Fail if the file does not exist.
        let flags: Int32 = SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX
        var newHandle: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(estateURL.path, &newHandle, flags, nil)
        guard rc == SQLITE_OK, let h = newHandle else {
            let msg = newHandle.map { String(cString: sqlite3_errmsg($0)) } ?? "sqlite3_open_v2 failed"
            sqlite3_close(newHandle)
            if rc == SQLITE_BUSY || rc == SQLITE_LOCKED {
                throw CommunityDaemonError.estateLocked(estateURL)
            }
            throw CommunityDaemonError.sqliteError(rc, "exclusive open: \(msg)")
        }

        // Apply the encryption key BEFORE any other access so SQLCipher can
        // decrypt page 1 (which contains the database schema). If this fails,
        // the key does not match the estate's encryption — a fail-closed condition.
        if let keyBytes = keyBytes {
            // Raw key (not passphrase): `PRAGMA key = "x'<hex>'"` uses the
            // 32 bytes directly as the cipher key, bypassing the KDF.
            // The double-quoted value is a name token that SQLite dequotes in PRAGMA grammar, not an
            // expression, so it does not depend on the DQS fallback the routed open turns off (EstateEncryptionMigrator.sqliteOpenV2).
            // The hex string is computed inline and never stored or logged.
            let keyHex = keyBytes.map { String(format: "%02x", $0) }.joined()
            let keySql = "PRAGMA key = \"x'\(keyHex)'\";"
            let keyRc = sqlite3_exec(h, keySql, nil, nil, nil)
            if keyRc != SQLITE_OK {
                // Do NOT include the key in the error — only the URL.
                sqlite3_close(h)
                throw CommunityDaemonError.keyMismatch(estateURL)
            }
            do {
                try EstateEncryptionMigrator.requireCipherActive(h, schema: "main")
            } catch {
                sqlite3_close(h)
                throw error
            }
        }

        // Set locking mode to EXCLUSIVE: after the first subsequent read, this
        // connection will hold the WAL write lock for its entire lifetime,
        // preventing any other writer from opening the estate.
        let lockRc = sqlite3_exec(h, "PRAGMA locking_mode=EXCLUSIVE;", nil, nil, nil)
        if lockRc != SQLITE_OK {
            let msg = String(cString: sqlite3_errmsg(h))
            sqlite3_close(h)
            throw CommunityDaemonError.sqliteError(lockRc, "locking_mode=EXCLUSIVE: \(msg)")
        }

        // Acquire the lock by issuing a lightweight read. PRAGMA locking_mode=EXCLUSIVE
        // does not immediately claim the WAL write lock — the first read or write does.
        // A schema read is cheap and acquires the necessary lock without modifying data.
        let readRc = sqlite3_exec(h, "SELECT count(*) FROM sqlite_master;", nil, nil, nil)
        if readRc != SQLITE_OK {
            let msg = String(cString: sqlite3_errmsg(h))
            sqlite3_close(h)
            if readRc == SQLITE_BUSY || readRc == SQLITE_LOCKED {
                throw CommunityDaemonError.estateLocked(estateURL)
            }
            throw CommunityDaemonError.sqliteError(readRc, "lock acquisition read: \(msg)")
        }

        self.handle = h
        log.debug("exclusive open acquired: \(self.estateURL.lastPathComponent)")
    }
}
