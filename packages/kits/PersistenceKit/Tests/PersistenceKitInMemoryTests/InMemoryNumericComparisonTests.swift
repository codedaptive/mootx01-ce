// InMemoryNumericComparisonTests.swift
//
// S-261: an InMemory predicate comparing an integer with a float follows SQLite.
// The integer compares by its exact value, without losing low bits, so the
// integer 2^53+1 is above the float 2^53. A NaN on either side of a comparison
// counts as NULL: eq, neq, the orderings and `in` are UNKNOWN, so no row
// matches them, and `not`, `and`, `or` and `literal` compose that UNKNOWN as
// S-233 does. An `in` with a matching member is TRUE even beside an UNKNOWN
// member, and an empty `in` is FALSE for a NaN as for any other value.
//
// Four answers do not change. The stored-value comparison that an upsert
// conflict uses is not a predicate: an integer and a float stay separate in an
// upsert. The same comparison compares the elements of a nested array, so an
// integer and a float stay incomparable inside an array, and a NaN nested in an
// array is not promoted to UNKNOWN. The `like` and bitmask tests on other
// columns are unchanged. The explicit NULL tests are unchanged (S-263): `isNull`
// is FALSE and `isNotNull` TRUE for a NaN, which is a value, not a stored NULL.
//
// Predicate coverage uses the public store API: `InMemoryStorage`
// rowStore query and count, focused row-store update and delete cases, and
// `datasetStore.queryRows`. The index tests compare a declared index with an
// unindexed store and with the `.or` scan, which forces a scan.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory

struct InMemoryNumericComparisonTests {

    // MARK: - Fixtures

    /// The kit id the fixture schemas declare.
    private let kit = "NumericComparisonTests"

    /// An opened, empty store holding table `m`. `columns` are the table's
    /// columns, the key `primaryKey` among them, and `indices` are declared.
    func openStorage(
        columns: [ColumnDeclaration], primaryKey: [String] = ["id"], indices: [IndexDeclaration] = []
    ) async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let table = TableDeclaration(name: numericTableName, columns: columns, primaryKey: primaryKey)
        try await storage.open(schema: SchemaDeclaration(kitID: kit, version: 1, tables: [table], indices: indices))
        return storage
    }

    /// A store holding `rows` in table `m` and in a dataset of the same columns,
    /// keyed by `key`: the TEXT `id` unless a test names another key. `columns`
    /// are the columns after `key`.
    func makeFixture(
        columns: [ColumnDeclaration], rows: [[String: TypedValue]], indices: [IndexDeclaration] = [],
        key: ColumnDeclaration = .text("id")
    ) async throws -> NumericFixture {
        let all = [key] + columns
        let storage = try await openStorage(columns: all, primaryKey: [key.name], indices: indices)
        for row in rows {
            _ = try await storage.rowStore.insert(table: numericTableName, values: row)
        }
        let dataset = UUID()
        try await storage.datasetStore.createDataset(
            id: dataset, schema: DatasetSchema(columns: all, primaryKeyColumn: key.name), indexes: []
        )
        try await storage.datasetStore.appendRows(id: dataset, rows: rows)
        return NumericFixture(storage: storage, dataset: dataset)
    }

    /// The ids of the rows of table `m` that `predicate` matches in the row store.
    func ids(_ storage: InMemoryStorage, _ predicate: StoragePredicate) async throws -> Set<String> {
        rowIDs(try await storage.rowStore.query(table: numericTableName, where: predicate, orderBy: [], limit: nil, offset: nil))
    }

    /// Checks each cell on the row store (query and count) and in the dataset
    /// (queryRows). A failure names the cell and the ids it returned.
    func expectCells(_ cells: [NumericCell], in fixture: NumericFixture) async throws {
        for cell in cells {
            let queried = try await fixture.storage.rowStore.query(
                table: numericTableName, where: cell.predicate, orderBy: [], limit: nil, offset: nil
            )
            let matched = rowIDs(queried)
            #expect(matched == cell.expected, "query \(cell.name): expected \(cell.expected.sorted()), got \(matched.sorted())")
            let counted = try await fixture.storage.rowStore.count(table: numericTableName, where: cell.predicate)
            #expect(counted == cell.expected.count, "count \(cell.name): expected \(cell.expected.count), got \(counted)")
            let inDataset = try await fixture.storage.datasetStore.queryRows(
                id: fixture.dataset, predicate: cell.predicate, orderBy: [], limit: nil, offset: nil, columns: nil
            )
            let datasetIDs = rowIDs(inDataset)
            #expect(datasetIDs == cell.expected, "dataset \(cell.name): expected \(cell.expected.sorted()), got \(datasetIDs.sorted())")
        }
    }

    // MARK: - Exact comparison between an integer and a float

    /// Each golden vector, in both operand directions: an integer column
    /// against a float operand, then a float column against an integer operand,
    /// the relation reversed. Each runs through the six operators, `in` and
    /// their `not`, on the row store and in a dataset.
    @Test(arguments: goldenVectors)
    func exactNumericComparisonMatrix(_ vector: NumericVector) async throws {
        let integerColumn = try await makeFixture(
            columns: [.int("n", nullable: true)], rows: [["id": .text("r"), "n": .int(vector.integer)]]
        )
        try await expectCells(relationCells(numericCol("n"), .float(vector.float), relation: vector.relation), in: integerColumn)

        let floatColumn = try await makeFixture(
            columns: [.float("n", nullable: true)], rows: [["id": .text("r"), "n": .float(vector.float)]]
        )
        try await expectCells(relationCells(numericCol("n"), .int(vector.integer), relation: -vector.relation), in: floatColumn)
    }

    // MARK: - NaN in each role

    /// A scalar NaN in each role (row value, operand, `in` member), for every
    /// supplied bit pattern, yields UNKNOWN in a comparison. `in` gives a match
    /// precedence over UNKNOWN; an empty list is FALSE. `not`, `and`, `or` and
    /// `literal` follow three-valued logic on the row store and in a dataset.
    @Test(arguments: nanPairs)
    func nanComparisonMatrix(_ pair: NaNPair) async throws {
        let fixture = try await makeFixture(
            columns: [.float("f", nullable: true), .int("i", nullable: true)],
            rows: [
                ["id": .text("nan"), "f": .float(pair.row), "i": .int(5)],
                ["id": .text("fin"), "f": .float(1.0), "i": .int(7)],
                ["id": .text("nul"), "f": .null, "i": .null],
            ]
        )
        try await expectCells(nanCells(pair), in: fixture)
    }
}
