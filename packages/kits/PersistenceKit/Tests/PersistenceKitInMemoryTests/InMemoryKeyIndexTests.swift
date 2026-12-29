// InMemoryKeyIndexTests.swift
//
// The InMemory delete path by primary key. A "visit" is one row a call ran its
// predicate (or an upsert its conflict check) on; the `rowsEvaluated` seam
// counts visits, and a test reads it before and after one delete. The visit
// tests pin how many rows a key-shaped delete reaches, on the public row store
// and on the sync-tagged path (`deleteSync`). Declared secondary indexes, and
// the query, count, update and upsert paths, are pinned in
// InMemoryDeclaredIndexTests.
// The equivalence tests run a delete on an indexable predicate and the same
// delete wrapped in `.or`, which the scan answers, on two identical stores,
// and check that the count, the delete notifications and the rows left behind
// agree. The rest pin the behaviour around key rewrites, rollback, schema
// operations and errors.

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

struct InMemoryKeyIndexTests {

    // MARK: - Fixtures

    let kit = "KeyIndexTests"

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// Opens version 1 of the test kit with `tables`.
    func openKit(_ storage: InMemoryStorage, _ tables: [TableDeclaration]) async throws {
        try await storage.open(schema: SchemaDeclaration(kitID: kit, version: 1, tables: tables))
    }

    /// `kv`: a TEXT primary key `id` and an INT value `v`.
    func kvTable() -> TableDeclaration {
        TableDeclaration(name: "kv", columns: [.text("id"), .int("v")], primaryKey: ["id"])
    }

    /// `kv` with a nullable TEXT primary key, for the case that stores a NULL key.
    func nullableKVTable() -> TableDeclaration {
        TableDeclaration(name: "kv", columns: [.text("id", nullable: true), .int("v")], primaryKey: ["id"])
    }

    /// One `kv` row.
    func kvRow(_ id: String, _ v: Int64) -> [String: TypedValue] {
        ["id": .text(id), "v": .int(v)]
    }

    /// A store whose `kv` holds `k0` through `k7`, with `v` equal to the index.
    func kvStoreWithEightRows() async throws -> InMemoryStorage {
        let storage = makeStorage()
        try await openKit(storage, [kvTable()])
        for index in 0..<8 {
            _ = try await storage.rowStore.insert(table: "kv", values: kvRow("k\(index)", Int64(index)))
        }
        return storage
    }

    /// A fixed UUID whose text holds hex letters (`0000A000-0000-4000-8000-00000000BCxx`).
    /// Its uppercase and lowercase spellings differ, so a case test is not vacuous.
    /// `tail` is the last byte, which lets one test name two distinct UUIDs.
    func letteredUUID(_ tail: UInt8) -> UUID {
        UUID(uuid: (0x00, 0x00, 0xA0, 0x00, 0x00, 0x00, 0x40, 0x00,
                    0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBC, tail))
    }

    /// `iix`: a composite primary key (term, item_id) and an INT value `v`.
    func iixTable() -> TableDeclaration {
        TableDeclaration(
            name: "iix",
            columns: [.text("term"), .text("item_id"), .int("v")],
            primaryKey: ["term", "item_id"]
        )
    }

    /// One `iix` row.
    func iixRow(_ term: String, _ item: String, v: Int64 = 0) -> [String: TypedValue] {
        ["term": .text(term), "item_id": .text(item), "v": .int(v)]
    }

    /// `id = key` on `table`.
    func idEquals(_ table: String, _ key: TypedValue) -> StoragePredicate {
        .eq(Column(table: table, name: "id"), key)
    }

    /// Runs `body`, and returns its result with the number of visits the
    /// storage's deletes made while it ran.
    func measuringVisits<T>(
        _ storage: InMemoryStorage,
        _ body: () async throws -> T
    ) async throws -> (result: T, visited: Int) {
        let before = await storage.rowsEvaluated()
        let result = try await body()
        let after = await storage.rowsEvaluated()
        return (result, after - before)
    }

    // MARK: - Visits: a key-shaped delete visits its candidates only

    /// An equality on a TEXT primary key names one of eight rows, so the
    /// delete should visit one row.
    @Test func textKeyEqualityVisitsOnlyTheNamedRow() async throws {
        let storage = try await kvStoreWithEightRows()
        let (deleted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(table: "kv", where: idEquals("kv", .text("k3")))
        }
        #expect(deleted == 1)
        #expect(visited == 1, "an equality on the key should visit the one row it names; visited \(visited) of 8")
    }

    /// The sync-tagged delete, `deleteSync` (used by `applyInbound`), runs the
    /// same delete loop with the `.syncApply` origin, so it visits the one row
    /// a key names as well.
    @Test func deleteSyncTextKeyEqualityVisitsOnlyTheNamedRow() async throws {
        let storage = try await kvStoreWithEightRows()
        let base = try #require(storage.rowStore as? InMemoryRowStore)
        let (deleted, visited) = try await measuringVisits(storage) {
            try await base.deleteSync(table: "kv", where: idEquals("kv", .text("k3")))
        }
        #expect(deleted == 1)
        #expect(visited == 1, "a sync-tagged equality on the key should visit the one row it names; visited \(visited) of 8")
    }

    /// The composite key (term, item_id) has two key columns, and each is
    /// queried on its own here. An equality on item_id names four of the eight
    /// rows; a conjunction of term and item_id names one.
    @Test func compositeKeyEqualitiesVisitTheirCandidates() async throws {
        let storage = makeStorage()
        try await openKit(storage, [iixTable()])
        for term in ["t0", "t1", "t2", "t3"] {
            for item in ["i0", "i1"] {
                _ = try await storage.rowStore.insert(table: "iix", values: iixRow(term, item))
            }
        }

        let (deletedByItem, visitedByItem) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(
                table: "iix",
                where: .eq(Column(table: "iix", name: "item_id"), .text("i1"))
            )
        }
        #expect(deletedByItem == 4)
        #expect(visitedByItem == 4,
                "an equality on the second key column should visit the four rows it names; visited \(visitedByItem)")

        // Four rows remain, all with item i0, and exactly one of them has term
        // t0. The conjunction may be answered from either conjunct: its term
        // conjunct names one remaining row and its item conjunct names four, so
        // a visit count above two means the item conjunct was used.
        let (deletedBoth, visitedBoth) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(table: "iix", where: .and([
                .eq(Column(table: "iix", name: "term"), .text("t0")),
                .eq(Column(table: "iix", name: "item_id"), .text("i0")),
            ]))
        }
        #expect(deletedBoth == 1)
        #expect(visitedBoth <= 2, "a conjunction on the key should visit at most two rows; visited \(visitedBoth)")
    }

    /// An `in` list on the key visits the rows it lists, and no others.
    @Test func inListVisitsOnlyTheListedRows() async throws {
        let storage = try await kvStoreWithEightRows()
        let (deleted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(
                table: "kv",
                where: .in(Column(table: "kv", name: "id"), [.text("k1"), .text("k2")])
            )
        }
        #expect(deleted == 2)
        #expect(visited == 2, "an in-list on the key should visit the two rows it lists; visited \(visited)")
    }

    /// A `.literal` wrapper changes only how SQL backends render the predicate;
    /// InMemory evaluates the wrapped equality, so the visit count is that of
    /// the bare equality.
    @Test func literalWrappedEqualityVisitsOnlyTheNamedRow() async throws {
        let storage = try await kvStoreWithEightRows()
        let (deleted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(table: "kv", where: .literal(idEquals("kv", .text("k5"))))
        }
        #expect(deleted == 1)
        #expect(visited == 1, "a literal-wrapped equality should visit the one row it names; visited \(visited)")
    }
}
