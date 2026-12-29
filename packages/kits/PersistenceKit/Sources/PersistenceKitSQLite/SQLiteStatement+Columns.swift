// SQLiteStatement+Columns.swift
//
// Reading the columns of a statement's current row.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteStatement {
    // MARK: - Column readers

    func columnCount() -> Int32 {
        guard let stmt else { return 0 }
        return sqlite3_column_count(stmt)
    }

    func columnName(_ index: Int32) -> String {
        guard let stmt, let p = sqlite3_column_name(stmt, index) else { return "" }
        return String(cString: p)
    }

    func columnType(_ index: Int32) -> Int32 {
        guard let stmt else { return SQLITE_NULL }
        return sqlite3_column_type(stmt, index)
    }

    package func columnInt64(_ index: Int32) -> Int64 {
        guard let stmt else { return 0 }
        return Int64(sqlite3_column_int64(stmt, index))
    }

    func columnDouble(_ index: Int32) -> Double {
        guard let stmt else { return 0 }
        return sqlite3_column_double(stmt, index)
    }

    /// The column's whole text, read by its byte count, so a stored NUL and
    /// what follows it reach the caller unchanged.
    /// `sqlite3_column_bytes` is read after `sqlite3_column_text`, the order
    /// SQLite documents for a text read.
    package func columnText(_ index: Int32) -> String? {
        guard let stmt, let p = sqlite3_column_text(stmt, index) else { return nil }
        let count = Int(sqlite3_column_bytes(stmt, index))
        return String(decoding: UnsafeBufferPointer(start: p, count: count), as: UTF8.self)
    }

    func columnBlob(_ index: Int32) -> Data? {
        guard let stmt else { return nil }
        // sqlite3_column_type SQLITE_NULL means the column IS NULL (key absent).
        // An empty blob (zero bytes) has type SQLITE_BLOB with count 0 — return
        // Data() rather than nil so callers can distinguish "absent" from "empty".
        guard sqlite3_column_type(stmt, index) != SQLITE_NULL else { return nil }
        let bytes = sqlite3_column_blob(stmt, index)
        let count = sqlite3_column_bytes(stmt, index)
        guard count > 0, let bytes else { return Data() }
        return Data(bytes: bytes, count: Int(count))
    }
}
