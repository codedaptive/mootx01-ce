// OpenExistingRawFixtures.swift
// OpenExistingSQLiteTests setup: the raw catalog helper.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

/// The names of every base table in the file at `url`, read on a raw connection
/// so the catalog check does not run through the code under test.
func openExistingTableList(at url: URL) throws -> [String] {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "catalog open failed: \(rc)")
    }
    var statement: OpaquePointer?
    guard sqlite3_prepare_v2(db, "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name", -1, &statement, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: "catalog prepare failed")
    }
    defer { sqlite3_finalize(statement) }
    var names: [String] = []
    while sqlite3_step(statement) == SQLITE_ROW {
        if let name = sqlite3_column_text(statement, 0) {
            names.append(String(cString: name))
        }
    }
    return names
}
