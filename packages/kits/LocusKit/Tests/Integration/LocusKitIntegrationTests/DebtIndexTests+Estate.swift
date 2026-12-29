// DebtIndexTests' estate builder, its read-the-file query helper, the
// predicate texts of the debt batch reads, and the SQL the counts compile to.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension DebtIndexTests {

    static let spanMask = DrawerFeatureFlags.spanIndexed.rawValue
    static let factMask = KGFact.factVectorsIndexedFlag

    /// A SQLite estate of `count` drawers and `count` facts, `owedPerMille`
    /// of each owed, one in fifty drawers tombstoned and one in ten facts
    /// retired. One template row of each is written through the store; the
    /// rest are cloned from it in SQL, so every row decodes as a real record.
    func estate(count: Int, owedPerMille: Int) async throws -> (DrawerStore, URL) {
        let url = TestStorage.tempURL()
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let seed = try await DrawerStore(storage: TestStorage.sqlite(url), now: now)
        try await seed.addDrawer(Drawer(id: "00000000-0000-4000-8000-000000000000", content: "template drawer",
            parentNodeId: "test-parent", addedBy: "bench", filedAt: now, embeddingModelID: "test-v1"), now: now)
        try await seed.addKGFact(KGFact(id: "00000000-0000-4000-8000-000000000000", subject: "s", predicate: "p",
            object: "o", sourceDrawerID: "", filedAt: now))
        var db: OpaquePointer?
        #expect(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        func columns(_ table: String) -> [String] {
            var stmt: OpaquePointer?, out: [String] = []
            sqlite3_prepare_v2(db, "PRAGMA table_info(\"\(table)\")", -1, &stmt, nil)
            while sqlite3_step(stmt) == SQLITE_ROW { out.append(String(cString: sqlite3_column_text(stmt, 1))) }
            sqlite3_finalize(stmt)
            return out
        }
        let id = "printf('%08x-0000-4000-8000-%012x', abs(random()) % 4294967296, n.i)"
        let owed = "(n.i % 1000) < \(owedPerMille)"
        let drawerExprs: [String: String] = [
            "id": id, "content": "t.content || ' ' || n.i",
            "tombstonedAt": "CASE WHEN n.i % 50 = 0 THEN '2026-01-02T00:00:00Z' END",
            "operationalBitmap": "(t.operationalBitmap & ~\(Self.spanMask)) | CASE WHEN \(owed) THEN 0 ELSE \(Self.spanMask) END",
        ]
        let factExprs: [String: String] = [
            "id": id, "adjectiveBitmap": "CASE WHEN n.i % 10 = 0 THEN 16 ELSE t.adjectiveBitmap END",
            "operationalBitmap": "(t.operationalBitmap & ~\(Self.factMask)) | CASE WHEN \(owed) THEN 0 ELSE \(Self.factMask) END",
        ]
        for (table, exprs) in [("drawers", drawerExprs), ("kg_facts", factExprs)] {
            let cols = columns(table)
            let sql = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < \(count)) "
                + "INSERT INTO \"\(table)\" (\(cols.map { "\"\($0)\"" }.joined(separator: ", "))) SELECT "
                + cols.map { exprs[$0] ?? "t.\"\($0)\"" }.joined(separator: ", ")
                + " FROM \"\(table)\" t, n WHERE t.id = '00000000-0000-4000-8000-000000000000'"
            #expect(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK, "\(String(cString: sqlite3_errmsg(db)))")
        }
        // The template rows are owed like any fresh row; settle them so the
        // owed share is exactly the clones'.
        #expect(sqlite3_exec(db, "UPDATE drawers SET operationalBitmap = operationalBitmap | \(Self.spanMask) WHERE id = '00000000-0000-4000-8000-000000000000'; "
            + "UPDATE kg_facts SET operationalBitmap = operationalBitmap | \(Self.factMask) WHERE id = '00000000-0000-4000-8000-000000000000'", nil, nil, nil) == SQLITE_OK)
        return (try await DrawerStore(storage: TestStorage.sqlite(url), now: now), url)
    }

    /// Column `column` of each row `sql` returns with `bindings`, read as text
    /// straight from the file.
    func query(_ url: URL, _ sql: String, _ bindings: [Any], column: Int32) -> [String] {
        var db: OpaquePointer?
        let openRc: Int32
        do {
            openRc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        } catch {
            Issue.record(error); return []
        }
        guard openRc == SQLITE_OK else { return [] }
        defer { sqlite3_close(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else { return [] }
        defer { sqlite3_finalize(stmt) }
        let transient = unsafeBitCast(-1, to: sqlite3_destructor_type.self)
        for (i, value) in bindings.enumerated() {
            if let int = value as? Int64 { sqlite3_bind_int64(stmt, Int32(i + 1), int) }
            else if let text = value as? String { sqlite3_bind_text(stmt, Int32(i + 1), text, -1, transient) }
        }
        var out: [String] = []
        while sqlite3_step(stmt) == SQLITE_ROW { out.append(String(cString: sqlite3_column_text(stmt, column))) }
        return out
    }

    // The predicate texts of the two debt batch reads, for the EXPLAIN plans.
    // factVectorDebtBatch also ANDs activeFactPredicate, which factPage omits.
    static let span = "(\"tombstonedAt\" IS NULL AND \"content\" != ? AND (\"operationalBitmap\" & ?) = 0)"
    static let fact = "(\"g_state_cluster\" < ? AND (\"operationalBitmap\" & ?) = 0)"
    static let spanPage = "SELECT * FROM \"drawers\" WHERE (\(span) AND \"id\" > ?) ORDER BY \"id\" ASC LIMIT 64"
    static let factPage = "SELECT * FROM \"kg_facts\" WHERE (\(fact) AND \"id\" > ?) ORDER BY \"id\" ASC LIMIT 64"

    // The counts bind nothing: each predicate is written as the literal text
    // its partial index's WHERE holds.
    static let floor = Int64(RowState.activeClusterUpperBoundRaw)
    static let spanLiteral = "(\"tombstonedAt\" IS NULL AND \"content\" != '' AND (\"operationalBitmap\" & \(spanMask)) = 0)"
    static let factLiteral = "(\"g_state_cluster\" < \(floor) AND (\"operationalBitmap\" & \(factMask)) = 0)"
    static let holderLiteral = "(\"g_state_cluster\" >= \(floor) AND (\"operationalBitmap\" & \(factMask)) = \(factMask))"
    static let spanCount = "SELECT COUNT(*) FROM \"drawers\" WHERE (\(spanLiteral))"
    static let factCount = "SELECT COUNT(*) FROM \"kg_facts\" WHERE (\(factLiteral))"
    static let holderCount = "SELECT COUNT(*) FROM \"kg_facts\" WHERE (\(holderLiteral))"
}
