// PostgreSQLDatasetStoreTests+QueryAndRecovery.swift
//
// PostgreSQLDatasetStoreTests: predicate filtering, projection, schema recovery after a cache
// miss and the type mapping
// (PostgreSQLDatasetStoreTests.swift holds the suite and its traits).

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
// @testable import for pgTypeToColumnType (internal module-level function
// used in the pure-function D8 mapping test).
@testable import PersistenceKitPostgreSQL

extension PostgreSQLDatasetStoreTests {
    // MARK: - Predicate filtering

    /// queryRows with a predicate returns only matching rows.
    @Test(.freshPostgreSQLDatabase) func predicate_filtersByValue() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "category", type: .text, nullable: false),
            ColumnDeclaration(name: "value",    type: .int,  nullable: false),
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["category": .text("A"), "value": .int(10)],
            ["category": .text("B"), "value": .int(20)],
            ["category": .text("A"), "value": .int(30)],
        ])

        let pred = StoragePredicate.eq(Column(table: "", name: "category"), .text("A"))
        let results = try await ds.queryRows(
            id: id, predicate: pred, orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(results.count == 2)
        for row in results {
            #expect(row["category"] == .text("A"))
        }
    }

    // MARK: - Projection

    /// columns: parameter restricts the returned rows to the listed columns.
    @Test(.freshPostgreSQLDatabase) func projection_returnsSubsetOfColumns() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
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

    /// An empty column list returns every dataset column, without the synthetic PK.
    /// The live, per-case database is required to exercise PostgreSQL's SELECT;
    /// its setup and teardown can take more than five seconds under server load.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func emptyProjection_returnsEveryColumn() async throws {
        let cs = try #require(pgTestURL(), "no database for this case")
        let storage = datasetStoreMakeStorage(cs)
        do {
            let ds = try storage.datasetStore
            let id = UUID()
            let schema = DatasetSchema(columns: [
                ColumnDeclaration(name: "col_a", type: .text, nullable: true),
                ColumnDeclaration(name: "col_b", type: .int, nullable: true),
            ])
            try await ds.createDataset(id: id, schema: schema, indexes: [])
            try await ds.appendRows(id: id, rows: [
                ["col_a": .text("hello"), "col_b": .int(42)]
            ])
            let results = try await ds.queryRows(
                id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: [])
            #expect(results.count == 1)
            let row = try #require(results.first)
            #expect(Set(row.values.keys) == ["col_a", "col_b"])
            #expect(row["col_a"] == .text("hello"))
            #expect(row["col_b"] == .int(42))
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    // MARK: - D8: Schema recovery (cache-miss round-trip)

    /// D8: queryRows on a fresh-cache storage derives the schema from
    /// information_schema and returns correct rows without `__ds_pk`.
    ///
    /// Storage1 creates the dataset (cache populated); storage2 opens the same
    /// estate (fresh empty cache). queryRows on ds2 triggers D8 recovery.
    @Test(.freshPostgreSQLDatabase) func schemaRecovery_queryRows_afterCacheMiss() async throws {
        guard let cs = pgTestURL() else { return }

        let estateID = UUID()
        let storage1 = makeStorageWithID(cs, estateID: estateID)
        defer { Task { await storage1.close() } }

        let ds1 = try storage1.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "name",  type: .text,  nullable: true),
            ColumnDeclaration(name: "score", type: .float, nullable: true),
        ])
        try await ds1.createDataset(id: id, schema: schema, indexes: [])
        try await ds1.appendRows(id: id, rows: [
            ["name": .text("Alice"), "score": .float(1.0)],
            ["name": .text("Bob"),   "score": .float(2.0)],
        ])

        // Simulate process restart: fresh storage over the same estate / DB, empty cache.
        let storage2 = makeStorageWithID(cs, estateID: estateID)
        defer { Task { await storage2.close() } }

        let ds2 = try storage2.datasetStore

        // D8 recovery path: schema cache is empty → derived from information_schema.
        let results = try await ds2.queryRows(
            id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil
        )

        #expect(results.count == 2, "expected 2 rows after D8 schema recovery")

        for row in results {
            // The synthetic __ds_pk column must NOT appear in results.
            #expect(
                row["__ds_pk"] == nil,
                "D8 recovery must exclude __ds_pk; got keys: \(Array(row.values.keys))"
            )
            // User columns must be present.
            #expect(row["name"] != nil, "expected 'name' column after D8 recovery")
            #expect(row["score"] != nil, "expected 'score' column after D8 recovery")
        }

        try await ds1.dropDataset(id: id)
    }

    /// D8: columnStats on a fresh-cache storage derives the schema and decodes
    /// DOUBLE PRECISION MIN/MAX as TypedValue.float(Double) — f64 wire rule.
    ///
    /// This is the specific failure mode D8 fixes: without a type hint from
    /// the cache, the decode path defaulted to integer, returning TypedValue.null
    /// for DOUBLE PRECISION aggregates.
    @Test(.freshPostgreSQLDatabase) func schemaRecovery_columnStats_f64AfterCacheMiss() async throws {
        guard let cs = pgTestURL() else { return }

        let estateID = UUID()
        let storage1 = makeStorageWithID(cs, estateID: estateID)
        defer { Task { await storage1.close() } }

        let ds1 = try storage1.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "value", type: .float, nullable: true),
        ])
        try await ds1.createDataset(id: id, schema: schema, indexes: [])
        try await ds1.appendRows(id: id, rows: [
            ["value": .float(1.5)],
            ["value": .float(3.14)],
        ])

        // Simulate process restart.
        let storage2 = makeStorageWithID(cs, estateID: estateID)
        defer { Task { await storage2.close() } }

        let ds2 = try storage2.datasetStore
        let stats = try await ds2.columnStats(id: id, column: "value")

        #expect(stats.count == 2, "expected count=2 after D8 recovery")

        // f64 wire rule: MIN/MAX must be TypedValue.float, never .null or .int.
        switch stats.min {
        case .float(let v):
            #expect(abs(v - 1.5) < 1e-10, "D8-recovered min should be 1.5, got \(v)")
        default:
            Issue.record("D8-recovered column_stats min for DOUBLE PRECISION must be .float, got \(stats.min)")
        }
        switch stats.max {
        case .float(let v):
            #expect(abs(v - 3.14) < 1e-10, "D8-recovered max should be 3.14, got \(v)")
        default:
            Issue.record("D8-recovered column_stats max for DOUBLE PRECISION must be .float, got \(stats.max)")
        }

        try await ds1.dropDataset(id: id)
    }

    // MARK: - D8: Pure-function mapping test (no server required)

    /// Verify `pgTypeToColumnType` is the exact inverse of `datasetPGTypeSQL`.
    /// No PostgreSQL server required — pure function. Always runs.
    ///
    /// Mapping limits tested:
    /// - "bigint" → .int  (covers .bitmap and .hlc at the wire level)
    /// - "bytea"  → .blob (covers .fingerprint at the wire level)
    @Test func pgTypeToColumnType_inverseMapping() {
        // Known mappings: information_schema.data_type string → expected ColumnType.
        let cases: [(String, ColumnType)] = [
            ("text",                     .text),
            ("uuid",                     .uuid),
            ("bigint",                   .int),       // .bitmap + .hlc also map to BIGINT
            ("timestamp with time zone", .timestamp),
            ("double precision",         .float),
            ("boolean",                  .bool),
            ("bytea",                    .blob),      // .fingerprint also maps to BYTEA
            ("jsonb",                    .json),
        ]
        for (dataType, expected) in cases {
            #expect(
                pgTypeToColumnType(dataType) == expected,
                "pgTypeToColumnType(\"\(dataType)\") should be \(expected)"
            )
        }

        // Unknown types must return nil (fail-closed).
        let unknowns = ["integer", "numeric", "character varying", "real", ""]
        for u in unknowns {
            #expect(
                pgTypeToColumnType(u) == nil,
                "pgTypeToColumnType(\"\(u)\") should be nil for unknown type"
            )
        }

        // Case-insensitivity: information_schema returns lowercase, but verify
        // that uppercase variants (from some PG drivers) also work.
        #expect(pgTypeToColumnType("TEXT") == .text)
        #expect(pgTypeToColumnType("BIGINT") == .int)
        #expect(pgTypeToColumnType("DOUBLE PRECISION") == .float)
    }
}
