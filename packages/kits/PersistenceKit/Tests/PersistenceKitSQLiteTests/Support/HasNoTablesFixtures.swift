// HasNoTablesFixtures.swift
// HasNoTablesSQLiteTests and HasNoTablesWrapperTests setup: the schema, and raw SQL and catalog reads on the file.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

/// A schema for kit `tx`. `tables` defaults to none.
func hasNoTablesTxSchema(tables: [TableDeclaration] = []) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "tx", version: 1, tables: tables, indices: [], migrations: [])
}
/// Runs `sql` on a raw connection to the file at `url`, creating the file if it is
/// absent, and closes the connection before returning. `sql` is a fixed test literal.
func hasNoTablesRawExec(_ sql: String, at url: URL) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "raw open failed: \(rc)")
    }
    guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: "raw exec failed: \(String(cString: sqlite3_errmsg(db)))")
    }
}
