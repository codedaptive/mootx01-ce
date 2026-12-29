// EstateEncryption.swift
//
// The plaintext-to-encrypted estate conversion. Standalone library, imported by
// the product installer (`mootx01 upgrade`) and by the other packages named in
// Package.swift.
//
//   EVERY FAILURE PATH LEAVES A WORKING ESTATE AT THE CANONICAL PATH.
//
// That invariant is the reason every function in this module is shaped as it is.
//
// The clone is PHYSICAL, via SQLCipher's sqlcipher_export() over an ATTACHed
// encrypted database — never a logical re-import through the capture seam. A
// logical clone would mint new row ids and lose trace rows, fingerprints, and
// the Merkle rollup, and would force a full re-encode. sqlcipher_export()
// copies every table, index, and trigger at the row level, so the encrypted
// copy is the same estate, not a re-telling of it. The one exception is the
// rowids of keyless, index-less tables, which sqlcipher_export renumbers: the
// ROWID PASS in exportEncryptedCopy restores them after the copy.
//
// This module talks to the raw sqlite3 C API (vendored SQLCipher amalgamation)
// on purpose: PersistenceKitSQLite's connection type is internal, and the
// migration needs ATTACH/DETACH and count queries on files it must never
// route through the substrate's open path (which has side effects like WAL
// conversion and permission stamping). The amalgamation registers
// sqlcipher_export() as an auto-extension, so it is available on every
// connection with no manual registration.
//
// PLATFORM. Only the system Trash seam is macOS-only; everything else builds
// everywhere.
//
// This file holds the enum declaration, `sqliteInitializeResult`, `sqliteOpenV2` and the DQS seam;
// the rest of the module is `extension EstateEncryptionMigrator` files in the subfolders. It keeps
// `sqliteOpenV2`, the zone's one raw `sqlite3_open_v2`, because scripts/check-sqlite-opens.py
// (ENTRY_POINTS) pins this path.

internal import EstateEncryptionSQLiteConfig
import SQLCipher

public enum EstateEncryptionMigrator {

    // MARK: - SQLite initialisation

    /// The return code of the first `sqlite3_initialize()` in this process, recorded once. Swift
    /// evaluates a `static let` on first use and never again, so every open routed through
    /// `sqliteOpenV2` reads this value and never a later `sqlite3_initialize()`. SQLCipher's extra
    /// initialisation can fail after SQLite has marked itself initialised, and a later call then
    /// returns `SQLITE_OK`, which would hide the failure. `sqlite3_open_v2` and
    /// `sqlite3_auto_extension` each call `sqlite3_initialize()` themselves when no initialisation
    /// has run, and that implicit call records nothing. Each open routed through `sqliteOpenV2`
    /// reads the recorded value before `sqlite3_open_v2`, under the test seam too. Where no other
    /// code has initialised SQLite first, the first such read is the process's first initialisation.
    static let sqliteInitializeResult: Int32 = sqlite3_initialize()

    /// Opens a SQLite database after checking the recorded initialisation result.
    ///
    /// The recorded result is read first, on every call and before any test seam is consulted, so
    /// the zone's one `sqlite3_initialize()` runs before every open routed through
    /// `sqliteOpenV2`, including an open whose seam result is `SQLITE_OK`. When the decision is
    /// not `SQLITE_OK`, `handle` is set to nil, nothing is opened, and
    /// `MigrationError.sqliteInitializeFailed(rc:)` is thrown: every open routed through
    /// `sqliteOpenV2` is refused until the process restarts. An ordinary `sqlite3_open_v2` failure
    /// returns its code and handle unchanged; the caller owns that handle. After a successful open,
    /// both DQS_DML and DQS_DDL are disabled and their effective values checked before return.
    /// A configuration failure closes the new connection, sets `handle` to nil, and returns the
    /// configuration's non-OK code (or `SQLITE_ERROR` if its effective value remains enabled).
    /// This is not an initialisation refusal. This function is the only `sqlite3_open*` call in the
    /// zone's Swift; every open in the zone goes through it.
    ///
    /// While `sqliteInitializeOverride` is set, its result replaces the recorded result in the
    /// refusal decision only. Nothing outside the tests sets it.
    public static func sqliteOpenV2(
        _ filename: String,
        _ handle: inout OpaquePointer?,
        _ flags: Int32,
        _ vfs: UnsafePointer<CChar>?
    ) throws -> Int32 {
        let recorded = sqliteInitializeResult
        let rc = sqliteInitializeOverride?.result ?? recorded
        guard rc == SQLITE_OK else {
            handle = nil
            throw MigrationError.sqliteInitializeFailed(rc: rc)
        }
        let openRC = sqlite3_open_v2(filename, &handle, flags, vfs)
        guard openRC == SQLITE_OK else { return openRC }
        guard let opened = handle else { return SQLITE_ERROR }
        for operation in [SQLITE_DBCONFIG_DQS_DML, SQLITE_DBCONFIG_DQS_DDL] {
            // A sentinel also catches an engine that reports success without writing the value.
            var effective: Int32 = -1
            let configRC: Int32
            if let seam = sqliteDQSOverride {
                configRC = seam.configure(opened, operation, &effective)
            } else {
                configRC = ee_sqlite_disable_dqs(opened, operation, &effective)
            }
            guard configRC == SQLITE_OK, effective == 0 else {
                // No statements have been prepared or connection ownership handed out yet.
                // Always perform the real close; the seam observes only its result, never replaces it.
                let closeRC = sqlite3_close(opened)
                handle = nil
                sqliteDQSOverride?.didClose(closeRC)
                return configRC == SQLITE_OK ? SQLITE_ERROR : configRC
            }
        }
        return SQLITE_OK
    }

    /// Task-scoped configuration fault and close observation for the routed-open tests only.
    /// The close observer receives a result, not a freed SQLite pointer.
    struct SQLiteDQSOverride: Sendable {
        let configure: @Sendable (OpaquePointer, Int32, inout Int32) -> Int32
        let didClose: @Sendable (Int32) -> Void
    }

    @TaskLocal static var sqliteDQSOverride: SQLiteDQSOverride? = nil
}
