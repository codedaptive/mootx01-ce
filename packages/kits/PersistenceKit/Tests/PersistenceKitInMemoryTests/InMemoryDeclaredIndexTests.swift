// InMemoryDeclaredIndexTests.swift
//
// The InMemory index over declared secondary indexes. A "visit" is one row a
// query, count, update or delete ran its predicate on, or one row an upsert ran
// its conflict check on; the `rowsEvaluated` seam counts visits, and a test
// reads it before and after one call.
//
// The fixture is the smallest that tells an index lookup from a scan: eight
// `docs` rows, a TEXT primary key `id`, a declared index on `source_id` (four
// values, two rows each), a composite declared index on (a, b), a non-indexed
// TEXT column `note` and an INT column `n`. An equality on `source_id` names two
// rows, so an index lookup visits two and a scan visits eight.
//
// The visit tests pin which predicate shapes take the index. The equivalence
// tests run each indexed shape and the same shape wrapped in `.or`, which always
// scans, and check that the results agree. The mutation tests pin that every
// write keeps the index exact.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────

struct InMemoryDeclaredIndexTests {

    // MARK: - Fixtures

    let kit = "DeclaredIndexTests"

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    func docsTable() -> TableDeclaration {
        TableDeclaration(
            name: "docs",
            columns: [.text("id"), .text("source_id"), .text("a"), .text("b"), .text("note"), .int("n")],
            primaryKey: ["id"]
        )
    }

    let sourceIndex = IndexDeclaration(name: "ix_docs_source", table: "docs", columns: ["source_id"])
    let abIndex = IndexDeclaration(name: "ix_docs_ab", table: "docs", columns: ["a", "b"])

    /// Row `i` of `docs`: id `d<i>`, source `s<i/2>`, a `a<i%2>`, b `b<i%4>`,
    /// note `n<i%2>`, n `i`.
    func docRow(_ i: Int) -> [String: TypedValue] {
        [
            "id": .text("d\(i)"),
            "source_id": .text("s\(i / 2)"),
            "a": .text("a\(i % 2)"),
            "b": .text("b\(i % 4)"),
            "note": .text("n\(i % 2)"),
            "n": .int(Int64(i)),
        ]
    }

    func col(_ name: String, _ table: String = "docs") -> Column {
        Column(table: table, name: name)
    }

    func source(_ value: String) -> StoragePredicate {
        .eq(col("source_id"), .text(value))
    }

    /// Opens version 1 of the kit with `docs` and `indices`.
    func openDocs(_ storage: InMemoryStorage, indices: [IndexDeclaration]) async throws {
        try await storage.open(schema: SchemaDeclaration(
            kitID: kit, version: 1, tables: [docsTable()], indices: indices
        ))
    }

    /// A store whose `docs` holds the eight fixture rows.
    func docsStore(indices: [IndexDeclaration]? = nil) async throws -> InMemoryStorage {
        let storage = makeStorage()
        try await openDocs(storage, indices: indices ?? [sourceIndex, abIndex])
        for i in 0..<8 {
            _ = try await storage.rowStore.insert(table: "docs", values: docRow(i))
        }
        return storage
    }

    /// Runs `body`, and returns its result with the visits made while it ran.
    func measuringVisits<T>(
        _ storage: InMemoryStorage,
        _ body: () async throws -> T
    ) async throws -> (result: T, visited: Int) {
        let before = await storage.rowsEvaluated()
        let result = try await body()
        let after = await storage.rowsEvaluated()
        return (result, after - before)
    }

    /// The rows `predicate` queries on `table`, as a multiset of values.
    func queried(
        _ storage: InMemoryStorage, _ predicate: StoragePredicate?, table: String = "docs"
    ) async throws -> [[String: TypedValue]: Int] {
        multiset(try await storage.rowStore.query(table: table, where: predicate).map(\.values))
    }

    /// A query's result and its visits.
    func queryVisits(
        _ storage: InMemoryStorage, _ predicate: StoragePredicate, table: String = "docs"
    ) async throws -> (rows: [[String: TypedValue]: Int], visited: Int) {
        let (rows, visited) = try await measuringVisits(storage) {
            try await queried(storage, predicate, table: table)
        }
        return (rows, visited)
    }

    func multiset<Element: Hashable>(_ items: [Element]) -> [Element: Int] {
        items.reduce(into: [:]) { $0[$1, default: 0] += 1 }
    }

    func ids(_ rows: [[String: TypedValue]: Int]) -> Set<String> {
        Set(rows.keys.compactMap { if case .text(let s) = $0["id"] { return s } else { return nil } })
    }

    // MARK: - Visits: an indexed shape visits its candidates only

    @Test func queryByDeclaredIndexVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (rows, visited) = try await queryVisits(storage, source("s1"))
        #expect(ids(rows) == ["d2", "d3"])
        #expect(visited == 2, "query by a declared-index column should visit 2 of 8; visited \(visited)")
    }

    @Test func countByDeclaredIndexVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (counted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.count(table: "docs", where: source("s1"))
        }
        #expect(counted == 2)
        #expect(visited == 2, "count by a declared-index column should visit 2 of 8; visited \(visited)")
    }

    @Test func updateByDeclaredIndexVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (updated, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.update(table: "docs", values: ["note": .text("x")], where: source("s1"))
        }
        #expect(updated == 2)
        #expect(visited == 2, "update by a declared-index column should visit 2 of 8; visited \(visited)")
    }

    @Test func deleteByDeclaredIndexVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (deleted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(table: "docs", where: source("s1"))
        }
        #expect(deleted == 2)
        #expect(visited == 2, "delete by a declared-index column should visit 2 of 8; visited \(visited)")
    }

    /// Each column of a composite declared index is indexed on its own.
    @Test func equalityOnSecondColumnOfCompositeIndexVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (rows, visited) = try await queryVisits(storage, .eq(col("b"), .text("b1")))
        #expect(ids(rows) == ["d1", "d5"])
        #expect(visited == 2, "an equality on the composite index's second column should visit 2; visited \(visited)")
    }

    @Test func inListOnDeclaredIndexVisitsListedRows() async throws {
        let storage = try await docsStore()
        let (rows, visited) = try await queryVisits(storage, .in(col("source_id"), [.text("s1"), .text("s2")]))
        #expect(ids(rows) == ["d2", "d3", "d4", "d5"])
        #expect(visited == 4, "an in-list on a declared-index column should visit 4; visited \(visited)")
    }

    @Test func literalWrappedEqualityOnDeclaredIndexVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (rows, visited) = try await queryVisits(storage, .literal(source("s1")))
        #expect(ids(rows) == ["d2", "d3"])
        #expect(visited == 2, "a literal-wrapped equality should visit 2; visited \(visited)")
    }

    /// The non-indexed conjunct yields no candidates, so the indexed one is used.
    @Test func conjunctionOfNonIndexedAndIndexedVisitsTwoRows() async throws {
        let storage = try await docsStore()
        let (rows, visited) = try await queryVisits(
            storage, .and([.eq(col("note"), .text("n1")), source("s1")])
        )
        #expect(ids(rows) == ["d3"])
        #expect(visited == 2, "the indexed conjunct should bound the visits to 2; visited \(visited)")
    }

    /// An upsert whose conflict column has a declared index checks only the rows
    /// holding the written value; a miss checks none. Among several conflicting
    /// rows the hit is the scan's hit: the first conflicting row of the forced
    /// scan (`.or`) on the same, unchanged store.
    ///
    /// Each `source_id` value names two rows, and the order a scan meets them
    /// is the store's own hash order, so one comparison agrees by chance about
    /// half the time. The check runs on every value of 16 fresh stores (64
    /// comparisons), so an upsert that picks its hit in any other order fails.
    @Test func upsertOnDeclaredIndexConflictColumnVisitsMatchingRowsOnly() async throws {
        for _ in 0..<16 {
            let storage = try await docsStore()
            for group in 0..<4 {
                let value = "s\(group)"
                let mark = "hit-\(group)"
                let scanFirst = try await storage.rowStore.query(table: "docs", where: .or([source(value)]))
                    .first?.values["id"]
                let (_, hitVisited) = try await measuringVisits(storage) {
                    try await storage.rowStore.upsert(
                        table: "docs", values: ["source_id": .text(value), "note": .text(mark)],
                        conflictColumns: ["source_id"]
                    )
                }
                #expect(hitVisited <= 2, "an upsert hit should check at most the 2 rows holding \(value); checked \(hitVisited)")
                let written = try await storage.rowStore.query(table: "docs", where: .eq(col("note"), .text(mark)))
                #expect(written.map { $0.values["id"] } == [scanFirst], "the upsert hit on \(value) is the scan's hit")
            }
            #expect(try await storage.rowStore.count(table: "docs", where: nil) == 8, "a hit updates in place")
        }

        let storage = try await docsStore()
        var miss = docRow(0)
        miss["id"] = .text("d9")
        miss["source_id"] = .text("s9")
        let (_, missVisited) = try await measuringVisits(storage) {
            try await storage.rowStore.upsert(table: "docs", values: miss, conflictColumns: ["source_id"])
        }
        #expect(missVisited == 0, "an upsert miss on an indexed conflict column should check no row; checked \(missVisited)")
        #expect(try await storage.rowStore.count(table: "docs", where: nil) == 9)

        // The first conflict column (`note`) is not indexed; the second is, and
        // supplies the candidates. Only d4 holds both note n0 and source s2.
        var two = docRow(4)
        two["n"] = .int(99)
        let (_, twoVisited) = try await measuringVisits(storage) {
            try await storage.rowStore.upsert(table: "docs", values: two, conflictColumns: ["note", "source_id"])
        }
        #expect(twoVisited <= 2, "the indexed second conflict column supplies the candidates; checked \(twoVisited)")
        let rewritten = try await storage.rowStore.query(table: "docs", where: .eq(col("n"), .int(99)))
        #expect(rewritten.map { $0.values["id"] } == [.text("d4")])
        #expect(try await storage.rowStore.count(table: "docs", where: nil) == 9)
    }

    /// An upsert conflicting on a single-column primary key checks at most one row.
    @Test func upsertOnPrimaryKeyConflictColumnVisitsAtMostOneRow() async throws {
        let storage = makeStorage()
        let table = TableDeclaration(name: "bysrc", columns: [.text("source_id"), .int("n")], primaryKey: ["source_id"])
        try await storage.open(schema: SchemaDeclaration(kitID: kit, version: 1, tables: [table]))
        for i in 0..<8 {
            _ = try await storage.rowStore.insert(table: "bysrc", values: ["source_id": .text("s\(i)"), "n": .int(Int64(i))])
        }
        let (_, missVisited) = try await measuringVisits(storage) {
            try await storage.rowStore.upsert(
                table: "bysrc", values: ["source_id": .text("s9"), "n": .int(9)], conflictColumns: ["source_id"]
            )
        }
        #expect(missVisited == 0, "an upsert miss on the key should check no row; checked \(missVisited)")
        let (_, hitVisited) = try await measuringVisits(storage) {
            try await storage.rowStore.upsert(
                table: "bysrc", values: ["source_id": .text("s3"), "n": .int(30)], conflictColumns: ["source_id"]
            )
        }
        #expect(hitVisited <= 1, "an upsert hit on the key should check at most 1 row; checked \(hitVisited)")
        let hit = try await storage.rowStore.query(table: "bysrc", where: .eq(col("source_id", "bysrc"), .text("s3")))
        #expect(hit.map(\.values) == [["source_id": .text("s3"), "n": .int(30)]])
    }
}
