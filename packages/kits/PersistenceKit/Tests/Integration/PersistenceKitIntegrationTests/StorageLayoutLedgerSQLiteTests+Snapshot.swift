import PersistenceKitSQLiteTestSupport
import SQLCipher
import Testing
import Foundation
import PersistenceKit

extension StorageLayoutLedgerSQLiteTests {
    func layoutSnapshot(_ db: OpaquePointer, at url: URL) throws -> [[String]] {
        func rows(_ sql: String) throws -> [[String]] {
            var statement: OpaquePointer?
            let result = sqlite3_prepare_v2(db, sql, -1, &statement, nil)
            try #require(result == SQLITE_OK)
            defer { sqlite3_finalize(statement) }
            var values = [[String]]()
            var step = sqlite3_step(statement)
            while step == SQLITE_ROW {
                values.append((0..<sqlite3_column_count(statement)).map { column in
                    let type = sqlite3_column_type(statement, column)
                    guard let bytes = sqlite3_column_blob(statement, column) else { return "\(type):" }
                    return "\(type):" + Data(bytes: bytes, count: Int(sqlite3_column_bytes(statement, column))).base64EncodedString()
                })
                step = sqlite3_step(statement)
            }
            try #require(step == SQLITE_DONE)
            return values
        }
        var snapshot = try rows("PRAGMA data_version") + rows("PRAGMA schema_version")
        snapshot += try rows("SELECT * FROM sqlite_master ORDER BY type, name")
        for table in try rawStrings("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name", at: url) {
            snapshot += try rows("SELECT * FROM \"\(table)\"")
        }
        return snapshot
    }
}
