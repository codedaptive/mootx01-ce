// InMemoryNullSemanticsTests.swift
//
// S-233: the InMemory backend evaluates predicates with SQLite's three-valued
// NULL logic. A column absent from the row reads as NULL, as a stored NULL
// does. A comparison (`eq`, `neq`, an ordering) is UNKNOWN when its column or
// its operand is NULL; `like` and a bitmask test are UNKNOWN when the column
// is NULL. `in` over an empty list is FALSE on every row, NULL included; over
// a non-empty list it is UNKNOWN when the column is NULL, else TRUE when a
// member equals the value, else UNKNOWN when a member is NULL, else FALSE.
// The null tests (`isNull`, `isNotNull`) and the constants (`isTrue`,
// `isFalse`) are never UNKNOWN. `not(UNKNOWN)` is UNKNOWN; `and` is FALSE if
// any conjunct is FALSE, else UNKNOWN if any is UNKNOWN, else TRUE; `or` is
// TRUE if any disjunct is TRUE, else UNKNOWN if any is UNKNOWN, else FALSE. A
// row matches only when the whole predicate is TRUE, for query, count, update
// and delete alike. Non-null comparisons keep their two-valued results.
//
// Every test runs through the public store API: `InMemoryStorage.rowStore`
// query, count, update and delete, and `InMemoryStorage.datasetStore.queryRows`.
//
// The fixture `t` holds four rows, one per NULL state of the nullable columns
// `v` (INT), `s` (TEXT) and `b` (INT, read as a bitmask):
//   n1: v 5,    s "abc", b 3   (non-null)
//   n2: v 7,    s "xyz", b 4   (non-null)
//   sn: v NULL, s NULL,  b NULL (stored NULL)
//   ab: none of v, s, b         (absent: the insert omits the nullable columns)
// On the NULL rows (`sn`, `ab`), and for a NULL operand or `in` member, a
// cell's expected id set is what SQLite returns for the same predicate: that
// NULL handling is what S-233 pins. On the non-null rows (`n1`, `n2`) the
// expected set is InMemory's current result. The incompatible-type cells
// (`eq` and `neq` of the INT column `v` against the text "5") differ from
// SQLite there: SQLite applies the column's INTEGER affinity to the text, so
// text '5' equals 5 and `n1` matches `eq`, not `neq`.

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

struct InMemoryNullSemanticsTests {

    // MARK: - Fixtures

    /// The kit id the fixture schemas declare.
    let kit = "NullSemanticsTests"

    /// A fresh, unopened InMemory store for a new estate.
    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// `t`: a TEXT primary key `id` and the nullable columns `v`, `s`, `b`.
    func table() -> TableDeclaration {
        TableDeclaration(
            name: nullsTableName,
            columns: [.text("id"), .int("v", nullable: true), .text("s", nullable: true), .int("b", nullable: true)],
            primaryKey: ["id"]
        )
    }

    /// The four fixture rows; `ab` omits every nullable column.
    private func fixtureRows() -> [[String: TypedValue]] {
        [
            ["id": .text("n1"), "v": .int(5), "s": .text("abc"), "b": .int(3)],
            ["id": .text("n2"), "v": .int(7), "s": .text("xyz"), "b": .int(4)],
            ["id": .text("sn"), "v": .null, "s": .null, "b": .null],
            ["id": .text("ab")],
        ]
    }

    /// A store whose `t` holds the fixture rows, with `indices` declared.
    func fixtureStore(indices: [IndexDeclaration] = []) async throws -> InMemoryStorage {
        let storage = makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: kit, version: 1, tables: [table()], indices: indices))
        for row in fixtureRows() {
            _ = try await storage.rowStore.insert(table: nullsTableName, values: row)
        }
        return storage
    }

    /// The ids of `rows`, which all carry a text `id`.
    func ids(_ rows: [[String: TypedValue]]) -> Set<String> {
        Set(rows.compactMap { row in
            if case .text(let id)? = row["id"] { return id }
            return nil
        })
    }

    /// The ids `predicate` queries on `t`.
    func queriedIDs(_ storage: InMemoryStorage, _ predicate: StoragePredicate) async throws -> Set<String> {
        ids(try await storage.rowStore.query(table: nullsTableName, where: predicate).map(\.values))
    }

    /// A store holding a dataset with the columns of `t` and the four fixture
    /// rows (`ab` omits every nullable column), and the dataset's id.
    private func datasetFixture() async throws -> (InMemoryStorage, UUID) {
        let storage = makeStorage()
        let id = UUID()
        try await storage.datasetStore.createDataset(
            id: id,
            schema: DatasetSchema(columns: table().columns, primaryKeyColumn: "id"),
            indexes: []
        )
        try await storage.datasetStore.appendRows(id: id, rows: fixtureRows())
        return (storage, id)
    }

    // MARK: - Gates 1-3: row store query and count per cell

    /// Each operator against the absent column, the stored NULL, a NULL operand
    /// and a non-null value: query returns the expected rows and count agrees.
    @Test(arguments: matrixCells)
    func operatorMatrix(_ cell: NullCell) async throws {
        try await expectCell(cell)
    }

    /// The connectives and `in` with a NULL member over the UNKNOWN leaves.
    @Test(arguments: compositionCells)
    func composition(_ cell: NullCell) async throws {
        try await expectCell(cell)
    }

    /// On a fresh row-store fixture, `query` by `cell.predicate` returns exactly
    /// `cell.expected` and `count` agrees with it.
    private func expectCell(_ cell: NullCell) async throws {
        let storage = try await fixtureStore()
        let matched = try await queriedIDs(storage, cell.predicate)
        #expect(matched == cell.expected, "query \(cell.name): expected \(cell.expected.sorted()), got \(matched.sorted())")
        let counted = try await storage.rowStore.count(table: nullsTableName, where: cell.predicate)
        #expect(counted == cell.expected.count, "count \(cell.name): expected \(cell.expected.count), got \(counted)")
    }

    // MARK: - Gates 1-3: dataset store queryRows per cell

    /// The operator matrix through `InMemoryStorage.datasetStore.queryRows`: the
    /// dataset store filters with the same three-valued rule as the row store.
    @Test(arguments: matrixCells)
    func datasetOperatorMatrix(_ cell: NullCell) async throws {
        try await expectDatasetCell(cell)
    }

    /// The connectives and `in` with a NULL member through the dataset store.
    @Test(arguments: compositionCells)
    func datasetComposition(_ cell: NullCell) async throws {
        try await expectDatasetCell(cell)
    }

    /// On a fresh dataset fixture, `queryRows` by `cell.predicate` returns
    /// exactly `cell.expected`.
    private func expectDatasetCell(_ cell: NullCell) async throws {
        let (storage, id) = try await datasetFixture()
        let rows = try await storage.datasetStore.queryRows(
            id: id, predicate: cell.predicate, orderBy: [], limit: nil, offset: nil, columns: nil
        )
        let matched = ids(rows.map(\.values))
        #expect(matched == cell.expected,
                "dataset \(cell.name): expected \(cell.expected.sorted()), got \(matched.sorted())")
    }
}
