// SQLiteDirectWriterFixtures.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

// MARK: - SQLiteDirectWriter helper (corruption and retry tests)

/// Minimal synchronous SQLite writer used by the corruption and retry tests
/// (§10.4, §10.9, §10.10, §10.B5, §10.B3).
/// Opens the database file directly, executes a raw SQL statement, and closes.
/// This bypasses the storage APIs intentionally — corruption is the point.
final class SQLiteDirectWriter {
    private var db: OpaquePointer?

    init(url: URL) throws {
        let code = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        guard code == SQLITE_OK else {
            throw TestError.sqliteOpen(code: code)
        }
    }

    func exec(_ sql: String) throws {
        var errMsg: UnsafeMutablePointer<CChar>? = nil
        let code = sqlite3_exec(db, sql, nil, nil, &errMsg)
        if code != SQLITE_OK {
            let msg = errMsg.map { String(cString: $0) } ?? "unknown"
            sqlite3_free(errMsg)
            throw TestError.sqliteExec(sql: sql, message: msg)
        }
    }

    func close() { sqlite3_close(db) }
}

enum TestError: Error {
    case sqliteOpen(code: Int32)
    case sqliteExec(sql: String, message: String)
}
