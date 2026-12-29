// KGFactVectorHolderIndexTests.swift (integration group: a real SQLite
// estate and its EXPLAIN QUERY PLAN). The unit pins for KGFact operational
// bit 14 (`factVectorsIndexed`) stay in the unit target's
// KGFactVectorsIndexedTests.swift.
//
// Failure mode pinned:
//  11. On SQLite the holder page and the holder count read the partial index
//      `idx_kg_facts_vector_holders_bytes`, which holds only the holders, instead
//      of walking every kg_facts row; the index's WHERE is the query's own
//      predicate.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
@testable import LocusKit

@Suite("KGFact factVectorsIndexed bit 14: holder index", .scratchDirectory)
struct KGFactVectorHolderIndexTests {

    private let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func fact(_ id: String, operational: Int64 = 0) -> KGFact {
        KGFact(id: id, subject: "s-\(id)", predicate: "p", object: "o",
               sourceDrawerID: "", operationalBitmap: operational, filedAt: now)
    }

    private func store() async throws -> (DrawerStore, any Storage, URL) {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        return (try await DrawerStore(storage: storage, now: now), storage, url)
    }

    /// `EXPLAIN QUERY PLAN` detail rows for `sql`, with `bindings` bound as
    /// integers in order, read straight from the estate file.
    private func plan(_ url: URL, _ sql: String, _ bindings: [Int64]) throws -> [String] {
        var db: OpaquePointer?
        guard try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK else { return [] }
        defer { sqlite3_close(db) }
        var stmt: OpaquePointer?
        guard sqlite3_prepare_v2(db, "EXPLAIN QUERY PLAN " + sql, -1, &stmt, nil) == SQLITE_OK else { return [] }
        defer { sqlite3_finalize(stmt) }
        for (i, value) in bindings.enumerated() { sqlite3_bind_int64(stmt, Int32(i + 1), value) }
        var details: [String] = []
        while sqlite3_step(stmt) == SQLITE_ROW { details.append(String(cString: sqlite3_column_text(stmt, 3))) }
        return details
    }

    @Test("on SQLite the holder page and count read the partial holder index, not every fact")
    func holderReadsUseThePartialIndex() async throws {
        let (store, _, url) = try await store()
        // Production shape: many active facts with vectors, retired facts
        // already swept (bit clear), and two holders.
        for i in 0..<200 {
            let id = String(format: "a%03d", i)
            try await store.addKGFact(fact(id))
            try await store.setFactVectorsIndexed(factID: id, indexed: true)
        }
        for id in ["r1", "r2", "h1", "h2"] {
            try await store.addKGFact(fact(id))
            try await store.withdrawKGFact(id: id, changedBy: "test", now: now)
        }
        try await store.setFactVectorsIndexed(factID: "r1", indexed: false)
        try await store.setFactVectorsIndexed(factID: "r2", indexed: false)
        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["h1", "h2"])
        #expect(try await store.retiredFactVectorHolders(limit: 10, afterFactID: "h1") == ["h2"])
        #expect(try await store.countRetiredFactVectorHolders() == 2)

        // The statements PersistenceKit compiles for the two reads (the
        // predicate binds the cluster floor, then mask and mask).
        let floor = Int64(RowState.activeClusterUpperBoundRaw), mask = KGFact.factVectorsIndexedFlag
        let page = try plan(url, "SELECT \"id\" FROM \"kg_facts\" WHERE (\"g_state_cluster\" >= ? AND (\"operationalBitmap\" & ?) = ?) "
            + "ORDER BY \"id\" ASC LIMIT 32", [floor, mask, mask])
        let count = try plan(url, "SELECT COUNT(*) FROM \"kg_facts\" WHERE (\"g_state_cluster\" >= ? AND (\"operationalBitmap\" & ?) = ?)",
            [floor, mask, mask])
        #expect(page.contains { $0.contains("idx_kg_facts_vector_holders") }, "page plan: \(page)")
        #expect(count.contains { $0.contains("idx_kg_facts_vector_holders") }, "count plan: \(count)")
        #expect(!page.contains { $0.hasPrefix("SCAN") }, "the page must not walk the table: \(page)")
    }
}
