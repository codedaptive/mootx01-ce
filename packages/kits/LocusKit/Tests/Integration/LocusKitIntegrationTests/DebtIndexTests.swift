// DebtIndexTests.swift (integration group: a real SQLite estate and its
// EXPLAIN plans). The bench that times these reads is the validation
// target's DebtIndexTests.debtReadCost.
//
// The span-encode duty's two debt reads and their counts, on SQLite:
//   - drawers owed their span vectors (active, non-empty, bit 27 clear):
//     `spanIndexDebtBatch` / `countSpanIndexDebt`;
//   - facts owed their two vectors (Cluster A, bit 14 clear):
//     `factVectorDebtBatch` / `countFactVectorDebt`.
// Pinned: each read returns what a plain scan of the predicate returns, and
// each is answered from its partial index (`idx_drawers_span_debt_bytes`,
// `idx_drawers_span_debt_count`, `idx_kg_facts_vector_debt_bytes`,
// `idx_kg_facts_vector_debt_count`) instead of walking the table. The three
// counts (span debt, fact debt, retired fact-vector holders) are written with
// literal values (`StoragePredicate.literal`), so each reads its partial
// index alone: no table column in its bytecode.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("Span-encode debt indices", .serialized, .scratchDirectory)
struct DebtIndexTests {

    @Test("the debt reads return the predicate's rows and are answered from their partial indices")
    func debtReadsUseThePartialIndices() async throws {
        let (store, url) = try await estate(count: 6_000, owedPerMille: 50)
        let floor = Int64(RowState.activeClusterUpperBoundRaw)
        // Plain scans of the predicates, the index kept out of it.
        let owedDrawers = query(url, "SELECT id FROM drawers NOT INDEXED WHERE tombstonedAt IS NULL AND content <> '' AND (operationalBitmap & \(Self.spanMask)) = 0 ORDER BY id", [], column: 0)
        let owedFacts = query(url, "SELECT id FROM kg_facts NOT INDEXED WHERE g_state_cluster < \(floor) AND (operationalBitmap & \(Self.factMask)) = 0 ORDER BY id", [], column: 0)
        try #require(owedDrawers.count >= 164 && owedFacts.count >= 164, "\(owedDrawers.count) drawers, \(owedFacts.count) facts owed")
        #expect(try await store.countSpanIndexDebt() == owedDrawers.count)
        #expect(try await store.countFactVectorDebt() == owedFacts.count)
        #expect(try await store.spanIndexDebtBatch(limit: 64).map(\.id) == Array(owedDrawers.prefix(64)))
        #expect(try await store.spanIndexDebtBatch(limit: 64, afterDrawerID: owedDrawers[99]).map(\.id) == Array(owedDrawers[100..<164]))
        #expect(try await store.factVectorDebtBatch(limit: 64).map(\.id) == Array(owedFacts.prefix(64)))
        #expect(try await store.factVectorDebtBatch(limit: 64, afterFactID: owedFacts[99]).map(\.id) == Array(owedFacts[100..<164]))

        let plans: [(String, [Any], String)] = [
            ("EXPLAIN QUERY PLAN " + Self.spanPage, ["", Self.spanMask, ""], "idx_drawers_span_debt_bytes"),
            ("EXPLAIN QUERY PLAN " + Self.spanCount, [], "idx_drawers_span_debt_count"),
            ("EXPLAIN QUERY PLAN " + Self.factPage, [floor, Self.factMask, ""], "idx_kg_facts_vector_debt_bytes"),
            ("EXPLAIN QUERY PLAN " + Self.factCount, [], "idx_kg_facts_vector_debt_count"),
            ("EXPLAIN QUERY PLAN " + Self.holderCount, [], "idx_kg_facts_vector_holders_bytes"),
        ]
        for (sql, bindings, index) in plans {
            let plan = query(url, sql, bindings, column: 3)
            #expect(plan.contains { $0.contains("INDEX \(index) ") || $0.hasSuffix("INDEX \(index)") }, "\(index): \(plan)")
            #expect(!plan.contains { $0.contains("TEMP B-TREE") }, "no sort: \(plan)")
        }
    }

    @Test("the three debt counts read their partial indices alone")
    func debtCountsAreIndexOnly() async throws {
        let (store, url) = try await estate(count: 6_000, owedPerMille: 50)
        // The literal each count writes is the one its index declares.
        #expect(try DrawerStore.spanIndexDebtPredicate.literalSQL() == Self.spanLiteral)
        #expect(try DrawerStore.factVectorDebtPredicate.literalSQL() == Self.factLiteral)
        #expect(try DrawerStore.retiredFactVectorHolderPredicate.literalSQL() == Self.holderLiteral)
        for (index, literal) in [("idx_drawers_span_debt_count", Self.spanLiteral), ("idx_kg_facts_vector_debt_count", Self.factLiteral),
                                 ("idx_kg_facts_vector_holders_bytes", Self.holderLiteral)] {
            let ddl = query(url, "SELECT sql FROM sqlite_master WHERE name = '\(index)'", [], column: 0)
            #expect(ddl.count == 1 && ddl[0].hasSuffix(" WHERE \(literal)"), "\(index): \(ddl)")
        }
        let holders = query(url, "SELECT COUNT(*) FROM kg_facts NOT INDEXED WHERE g_state_cluster >= \(Self.floor) AND (operationalBitmap & \(Self.factMask)) != 0", [], column: 0)
        #expect(try await store.countRetiredFactVectorHolders() == Int(holders.first ?? "") ?? -1)
        try #require((Int(holders.first ?? "") ?? 0) > 0)

        // Root pages tell a cursor on the table from a cursor on the index.
        func root(_ name: String) -> String { query(url, "SELECT rootpage FROM sqlite_master WHERE name = '\(name)'", [], column: 0).first ?? "" }
        for (sql, table, index) in [(Self.spanCount, "drawers", "idx_drawers_span_debt_count"),
                                    (Self.factCount, "kg_facts", "idx_kg_facts_vector_debt_count"),
                                    (Self.holderCount, "kg_facts", "idx_kg_facts_vector_holders_bytes")] {
            let opcodes = query(url, "EXPLAIN " + sql, [], column: 1)
            let p1 = query(url, "EXPLAIN " + sql, [], column: 2)
            let p2 = query(url, "EXPLAIN " + sql, [], column: 3)
            let ops = (0..<opcodes.count).map { (opcodes[$0], p1[$0], p2[$0]) }
            let tableCursors = Set(ops.filter { $0.0 == "OpenRead" && $0.2 == root(table) }.map(\.1))
            #expect(ops.contains { $0.0 == "OpenRead" && $0.2 == root(index) }, "\(index) opened: \(ops)")
            #expect(!ops.contains { $0.0 == "Column" && tableCursors.contains($0.1) }, "\(index): a table column is read: \(ops)")
        }
    }
}
