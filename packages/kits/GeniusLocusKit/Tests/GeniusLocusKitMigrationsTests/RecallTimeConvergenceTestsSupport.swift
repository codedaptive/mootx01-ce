import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing

// Shared setup for the RecallTimeConvergenceTests suite: the SQLite storage, the raw-SQL trace
// seed and the stored-text and decoded-row readers.

extension RecallTimeConvergenceTests {
    func storage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
    }

    /// A trace row exactly as an earlier Rust build left it: `recalledAt` is
    /// the raw text that build wrote, put in with SQL so the Swift writer
    /// cannot reformat it.
    func seed(_ url: URL, id: String, recalledAt: String) throws {
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(opened == SQLITE_OK)
        defer { sqlite3_close(db) }
        let sql = """
            INSERT INTO recall_trace (id, target, recalledAt, score, operationalBitmap, door)
            VALUES ('\(id)', 'drawer-\(id)', '\(recalledAt)', 0.5, 1, 'guess')
            """
        #expect(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
    }

    /// The stored `recalledAt` text of every row, read with SQL.
    func storedTexts(_ url: URL) throws -> [String: String] {
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(opened == SQLITE_OK)
        defer { sqlite3_close(db) }
        var statement: OpaquePointer?
        #expect(sqlite3_prepare_v2(db, "SELECT id, recalledAt FROM recall_trace", -1, &statement, nil) == SQLITE_OK)
        defer { sqlite3_finalize(statement) }
        var texts: [String: String] = [:]
        while sqlite3_step(statement) == SQLITE_ROW {
            texts[String(cString: sqlite3_column_text(statement, 0))] = String(cString: sqlite3_column_text(statement, 1))
        }
        return texts
    }

    func rows(_ storage: any Storage) async throws -> [String: [String: TypedValue]] {
        var out: [String: [String: TypedValue]] = [:]
        for row in try await storage.rowStore.query(table: "recall_trace", where: nil) {
            guard case .text(let id)? = row["id"] else { continue }
            out[id] = row.values
        }
        return out
    }
}
