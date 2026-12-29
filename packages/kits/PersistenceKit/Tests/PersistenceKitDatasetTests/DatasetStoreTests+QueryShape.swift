// DatasetStoreTests+QueryShape.swift

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension DatasetStoreTests {
    // MARK: - Explicit PK pre-sort

    /// When a PK column is declared, `appendRows` pre-sorts rows by that
    /// column before insertion. Querying with ORDER BY the PK column
    /// returns ascending order regardless of the append order.
    @Test func explicitPK_preSort_orderMatches() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(
            columns: [
                ColumnDeclaration(name: "rank", type: .int, nullable: false)
            ],
            primaryKeyColumn: "rank"
        )
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        // Append out-of-order: 3, 1, 2 — pre-sort should reorder to 1, 2, 3.
        let rows: [[String: TypedValue]] = [
            ["rank": .int(3)],
            ["rank": .int(1)],
            ["rank": .int(2)],
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "rank"), direction: .ascending)],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 3)
        #expect(results[0]["rank"] == .int(1))
        #expect(results[1]["rank"] == .int(2))
        #expect(results[2]["rank"] == .int(3))
    }

    // MARK: - Secondary index declaration

    /// Secondary indexes declared in `createDataset` must not cause errors,
    /// and queries over the table must return the correct result.
    @Test func secondaryIndex_creation_noError() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "name", type: .text, nullable: true),
            ColumnDeclaration(name: "age", type: .int, nullable: true),
        ])
        let indexes = [
            DatasetIndexDeclaration(column: "name", unique: false),
            DatasetIndexDeclaration(column: "age",  unique: true),
        ]
        try await ds.createDataset(id: id, schema: schema, indexes: indexes)
        try await ds.appendRows(id: id, rows: [["name": .text("Newton"), "age": .int(51)]])
        let results = try await ds.queryRows(
            id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(results.count == 1)
        #expect(results[0]["name"] == .text("Newton"))
    }

    // MARK: - Predicate filtering

    /// `queryRows` with a predicate must return only matching rows.
    @Test func predicate_filtersByValue() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "category", type: .text, nullable: false),
            ColumnDeclaration(name: "value",    type: .int,  nullable: false),
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        let rows: [[String: TypedValue]] = [
            ["category": .text("A"), "value": .int(10)],
            ["category": .text("B"), "value": .int(20)],
            ["category": .text("A"), "value": .int(30)],
        ]
        try await ds.appendRows(id: id, rows: rows)

        // Column.table is ignored by both the SQLite predicate compiler and
        // the InMemory PredicateEvaluator — only Column.name is used.
        let predicate = StoragePredicate.eq(Column(table: "", name: "category"), .text("A"))
        let results = try await ds.queryRows(
            id: id,
            predicate: predicate,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 2)
        for row in results {
            #expect(row["category"] == .text("A"))
        }
    }

    // MARK: - Projection

    /// `columns:` parameter restricts returned row to only the listed columns.
    @Test func projection_returnsSubsetOfColumns() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "col_a", type: .text, nullable: true),
            ColumnDeclaration(name: "col_b", type: .int,  nullable: true),
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["col_a": .text("hello"), "col_b": .int(42)]
        ])
        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: ["col_a"]   // project col_a only
        )
        #expect(results.count == 1)
        #expect(results[0]["col_a"] == .text("hello"))
        #expect(results[0]["col_b"] == nil)  // excluded by projection
    }

    /// InMemory returns every dataset column for an empty `columns` list,
    /// as it does for `nil`.
    @Test func emptyProjection_returnsEveryColumn_inMemory() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "col_a", type: .text, nullable: true),
            ColumnDeclaration(name: "col_b", type: .int,  nullable: true),
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["col_a": .text("hello"), "col_b": .int(42)]
        ])
        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: []
        )
        #expect(results.count == 1)
        #expect(results.first?["col_a"] == .text("hello"))
        #expect(results.first?["col_b"] == .int(42))
    }

    /// The SQLite twin of `emptyProjection_returnsEveryColumn_inMemory`: the
    /// shipping dataset backend reads every column for `[]`.
    @Test func emptyProjection_returnsEveryColumn_sqlite() async throws {
        let ds = try makeSQLite().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "col_a", type: .text, nullable: true),
            ColumnDeclaration(name: "col_b", type: .int,  nullable: true),
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["col_a": .text("hello"), "col_b": .int(42)]
        ])
        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: []
        )
        #expect(results.count == 1)
        #expect(results.first?["col_a"] == .text("hello"))
        #expect(results.first?["col_b"] == .int(42))
    }

    // MARK: - Limit + offset pagination

    @Test func limitAndOffset_paginates() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "n", type: .int, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        // Append 1..5 with an explicit PK so ORDER BY returns a stable sequence.
        let schema2 = DatasetSchema(
            columns: [ColumnDeclaration(name: "n", type: .int, nullable: false)],
            primaryKeyColumn: nil   // no UUID PK; rely on ORDER BY
        )
        _ = schema2  // declared to illustrate intent; we use `schema` above
        let rows: [[String: TypedValue]] = (1...5).map { ["n": .int(Int64($0))] }
        try await ds.appendRows(id: id, rows: rows)

        let page = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "n"), direction: .ascending)],
            limit: 2,
            offset: 1,
            columns: nil
        )
        // With limit=2 and offset=1, we skip the first row (n=1) and get n=2, n=3.
        #expect(page.count == 2)
        #expect(page[0]["n"] == .int(2))
        #expect(page[1]["n"] == .int(3))
    }
}
