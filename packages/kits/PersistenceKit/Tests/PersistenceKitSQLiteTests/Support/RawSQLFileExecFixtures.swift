// RawSQLFileExecFixtures.swift
// Raw SQL on a database file, bypassing the kit: SQLiteAuditChronologicalOrderTests,
// SQLiteCorruptUUIDReadBackTests, SQLiteCorruptTimestampReadBackTests and SQLiteCorruptAuditUUIDTests use it.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

/// Execute a raw SQL statement against a SQLite file, bypassing the kit. Used to
/// simulate a pre-migration estate and to corrupt stored values for negative-path testing.
func rawSQLFileExec(_ dbURL: URL, _ sql: String) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(dbURL.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "rawExec open failed: \(rc)")
    }
    var errMsg: UnsafeMutablePointer<CChar>?
    let rc2 = sqlite3_exec(db, sql, nil, nil, &errMsg)
    if rc2 != SQLITE_OK {
        let msg = errMsg.map { String(cString: $0) } ?? "exec failed"
        sqlite3_free(errMsg)
        throw StorageError.backendError(underlying: msg)
    }
}
