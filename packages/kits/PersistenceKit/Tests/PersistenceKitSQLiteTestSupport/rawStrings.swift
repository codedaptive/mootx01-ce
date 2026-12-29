import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

public func rawStrings(_ sql: String, at url: URL) throws -> [String] {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "raw open failed: \(rc)")
    }
    var statement: OpaquePointer?
    guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: "raw prepare failed")
    }
    defer { sqlite3_finalize(statement) }
    var values: [String] = []
    while sqlite3_step(statement) == SQLITE_ROW {
        if let text = sqlite3_column_text(statement, 0) {
            values.append(String(cString: text))
        }
    }
    return values
}
