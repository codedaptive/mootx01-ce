import Foundation
import SQLCipher
import Testing

func migrationRows(at url: URL) throws -> [String: String] {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    var statement: OpaquePointer?
    try #require(sqlite3_prepare_v2(db, "SELECT key, value FROM control", -1, &statement, nil) == SQLITE_OK)
    defer { sqlite3_finalize(statement) }
    var rows: [String: String] = [:]
    var result = sqlite3_step(statement)
    while result == SQLITE_ROW {
        let key = try #require(sqlite3_column_text(statement, 0))
        let value = try #require(sqlite3_column_text(statement, 1))
        rows[String(cString: key)] = String(cString: value)
        result = sqlite3_step(statement)
    }
    try #require(result == SQLITE_DONE)
    return rows
}
