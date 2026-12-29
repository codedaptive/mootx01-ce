// DebtIndexTests.swift (validation group: the measured cost of the
// span-encode duty's debt reads). What the reads return and which partial
// index answers each are pinned by the integration target's DebtIndexTests.
//
// The bench (skipped unless MOOT_DEBT_BENCH_N is set) times each read at
// N drawers and N facts with 0%, 8% and 100% of them owed:
//
//   MOOT_DEBT_BENCH_N=1000000 SWIFT_TEST_ARGS="-c release -Xswiftc -enable-testing --filter DebtIndexTests" \
//     make test-one DIR=packages/kits/LocusKit GROUP=validation

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("Span-encode debt indices", .serialized, .scratchDirectory)
struct DebtIndexTests {

    private static let spanMask = DrawerFeatureFlags.spanIndexed.rawValue
    private static let factMask = KGFact.factVectorsIndexedFlag

    /// A SQLite estate of `count` drawers and `count` facts, `owedPerMille`
    /// of each owed, one in fifty drawers tombstoned and one in ten facts
    /// retired. One template row of each is written through the store; the
    /// rest are cloned from it in SQL, so every row decodes as a real record.
    private func estate(count: Int, owedPerMille: Int) async throws -> (DrawerStore, URL) {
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
    private func query(_ url: URL, _ sql: String, _ bindings: [Any], column: Int32) -> [String] {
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

    @Test func debtReadCost() async throws {
        guard let raw = ProcessInfo.processInfo.environment["MOOT_DEBT_BENCH_N"], let count = Int(raw), count > 0 else { return }
        let clock = ContinuousClock()
        func ms(_ d: Duration) -> Double { Double(d.components.seconds) * 1000 + Double(d.components.attoseconds) / 1e15 }
        for owedPerMille in [0, 80, 1000] {
            let (store, url) = try await estate(count: count, owedPerMille: owedPerMille)
            let midDrawer = query(url, "SELECT id FROM drawers ORDER BY id LIMIT 1 OFFSET \(count / 2)", [], column: 0)[0]
            let midFact = query(url, "SELECT id FROM kg_facts ORDER BY id LIMIT 1 OFFSET \(count / 2)", [], column: 0)[0]
            let reads: [(String, () async throws -> Void)] = [
                ("span page", { _ = try await store.spanIndexDebtBatch(limit: 64) }),
                ("span page after cursor", { _ = try await store.spanIndexDebtBatch(limit: 64, afterDrawerID: midDrawer) }),
                ("span count", { _ = try await store.countSpanIndexDebt() }),
                ("fact page", { _ = try await store.factVectorDebtBatch(limit: 64) }),
                ("fact page after cursor", { _ = try await store.factVectorDebtBatch(limit: 64, afterFactID: midFact) }),
                ("fact count", { _ = try await store.countFactVectorDebt() }),
                ("holder count", { _ = try await store.countRetiredFactVectorHolders() }),
            ]
            for (name, read) in reads {
                try await read()
                let total = try await clock.measure { for _ in 0..<10 { try await read() } }
                print(String(format: "BENCH N=%d owed=%d%% %@: %.3f ms", count, owedPerMille / 10, name, ms(total) / 10))
            }
        }
    }
}
