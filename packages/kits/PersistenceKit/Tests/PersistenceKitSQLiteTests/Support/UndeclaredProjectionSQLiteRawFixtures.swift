// UndeclaredProjectionSQLiteRawFixtures.swift
// UndeclaredProjectionSQLiteTests setup: raw SQL on a fresh connection and the backendError text reader.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// Execute raw SQL against a SQLite file on a fresh connection, bypassing the kit.
/// Used to add physical columns the declaration does not name and to break a
/// dataset's schema discovery. A failure throws `backendError` carrying SQLite's message.
func execRawSQL(_ dbURL: URL, _ sql: String) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(dbURL.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "raw SQL open failed: \(rc)")
    }
    var errMsg: UnsafeMutablePointer<CChar>?
    let rc2 = sqlite3_exec(db, sql, nil, nil, &errMsg)
    if rc2 != SQLITE_OK {
        let msg = errMsg.map { String(cString: $0) } ?? "exec failed"
        sqlite3_free(errMsg)
        throw StorageError.backendError(underlying: msg)
    }
}

/// The text of a `backendError`, or nil for any other outcome.
func undeclaredProjectionBackendErrorText(_ error: StorageError?) -> String? {
    guard case .backendError(let underlying)? = error else { return nil }
    return underlying
}
