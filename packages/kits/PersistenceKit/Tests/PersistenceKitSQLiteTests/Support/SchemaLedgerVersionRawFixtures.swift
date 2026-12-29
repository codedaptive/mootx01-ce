// SchemaLedgerVersionRawFixtures.swift
// SchemaLedgerVersionTests setup: the raw ledger and catalog looks, and the file bytes.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

/// The ledger row for kit `k` as stored: its version rendered as text and the
/// SQLite storage class (`typeof`). nil when there is no row. Read on a raw
/// connection so the check does not run through the code under test.
func rawLedgerRowForK(at url: URL) throws -> (value: String, storageClass: String)? {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "raw open failed: \(rc)")
    }
    var statement: OpaquePointer?
    let sql = "SELECT CAST(version AS TEXT), typeof(version) FROM _storagekit_migrations WHERE kit_id = 'k'"
    guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
    }
    defer { sqlite3_finalize(statement) }
    guard sqlite3_step(statement) == SQLITE_ROW,
          let value = sqlite3_column_text(statement, 0),
          let kind = sqlite3_column_text(statement, 1) else {
        return nil
    }
    return (String(cString: value), String(cString: kind))
}
/// Whether `main.sqlite_master` names `_storagekit_migrations`, read on a raw
/// read-only connection so the check neither writes nor runs through the code
/// under test. A failed open, prepare or step throws, never reads as absent.
func rawHasLedger(at url: URL) throws -> Bool {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "raw read-only open failed: \(rc)")
    }
    var statement: OpaquePointer?
    let sql = "SELECT COUNT(*) FROM sqlite_master WHERE name = '_storagekit_migrations'"
    guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
    }
    defer { sqlite3_finalize(statement) }
    guard sqlite3_step(statement) == SQLITE_ROW else {
        throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
    }
    return sqlite3_column_int64(statement, 0) != 0
}
