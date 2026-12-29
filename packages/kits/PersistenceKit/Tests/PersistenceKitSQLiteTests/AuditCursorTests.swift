// AuditCursorTests.swift
//
// The audit log's cursor read (`AuditLog.iterate(after:rowID: nil, limit:)`):
// a page of events strictly after an HLC, in HLC order. Pinned: on SQLite the
// read walks `_storagekit_audit_chrono` from the cursor and stops at the
// limit, with no sort of the log. The duty census and the anomaly sweep fold
// the audit log a page at a time from a stored cursor, so without the index
// every page read sorted every audit row.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import SubstrateTypes
import Testing
import PersistenceKitTestSupport

@Suite("Audit cursor read", .serialized, .persistenceScratchDirectory)
struct AuditCursorTests {

    private static let base: Int64 = 1_790_000_000_000

    /// A SQLite storage whose audit log holds `count` events, written in SQL
    /// with ascending HLCs (four logical ticks per millisecond).
    private func storageWithLog(_ count: Int) async throws -> (SQLiteStorage, URL) {
        let url = PersistenceScratchDirectory.url("audit-cursor.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        try await storage.open(schema: SchemaDeclaration(kitID: "AuditCursor", version: 1, tables: []))
        let id = "upper(printf('%08x-0000-4000-8000-%012x', abs(random()) % 4294967296, n.i))"
        try exec(url, """
            WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < \(count - 1))
            INSERT INTO "_storagekit_audit" ("event_id", "hlc", "physical_time", "logical_count", "node_id",
              "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor")
            SELECT \(id), n.i, \(Self.base) + n.i / 4, n.i % 4, 1, '00000000-0000-0000-0000-000000000000', \(id),
              'capture', 0, 0, 0, 0, 0, 'test' FROM n
            """)
        return (storage, url)
    }

    private func exec(_ url: URL, _ sql: String) throws {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK else { throw CancellationError() }
        defer { sqlite3_close(db) }
        guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
            Issue.record("sql failed: \(String(cString: sqlite3_errmsg(db)))"); return
        }
    }

    private func cursorPlan(_ url: URL) throws -> [String] {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK else { return [] }
        defer { sqlite3_close(db) }
        var stmt: OpaquePointer?
        let sql = """
            EXPLAIN QUERY PLAN SELECT * FROM "_storagekit_audit" WHERE ("physical_time", "logical_count", "node_id") > (?, ?, ?)
            ORDER BY "physical_time" ASC, "logical_count" ASC, "node_id" ASC LIMIT 512
            """
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else { return [] }
        defer { sqlite3_finalize(stmt) }
        sqlite3_bind_int64(stmt, 1, Self.base); sqlite3_bind_int64(stmt, 2, 0); sqlite3_bind_int64(stmt, 3, 1)
        var out: [String] = []
        while sqlite3_step(stmt) == SQLITE_ROW { out.append(String(cString: sqlite3_column_text(stmt, 3))) }
        return out
    }

    @Test("the cursor read walks the chronological index and pages chain")
    func cursorReadWalksTheChronologicalIndex() async throws {
        let (storage, url) = try await storageWithLog(2_000)
        let plan = try cursorPlan(url)
        #expect(plan.contains { $0.contains("_storagekit_audit_chrono") }, "plan: \(plan)")
        #expect(!plan.contains { $0.contains("TEMP B-TREE") }, "no sort: \(plan)")
        let first = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 512)
        let second = try await storage.auditLog.iterate(after: first.last?.hlc, rowID: nil, limit: 512)
        #expect(first.count == 512 && second.count == 512)
        func key(_ h: HLC) -> [Int64] { [h.physicalTime, Int64(h.logicalCount), Int64(h.nodeID)] }
        let all = first + second
        #expect(zip(all, all.dropFirst()).allSatisfy { key($0.hlc).lexicographicallyPrecedes(key($1.hlc)) })
        await storage.close()
    }
}
