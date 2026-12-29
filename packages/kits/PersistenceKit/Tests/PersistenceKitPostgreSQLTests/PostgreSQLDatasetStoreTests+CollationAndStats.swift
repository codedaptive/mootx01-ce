// PostgreSQLDatasetStoreTests+CollationAndStats.swift
//
// PostgreSQLDatasetStoreTests: C-collation TEXT ordering and columnStats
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
    // MARK: - C-collation TEXT ordering

    /// PostgreSQL TEXT columns in dataset tables carry COLLATE "C" in their
    /// CREATE TABLE DDL (byte-order lock, matching SQLite BINARY default).
    ///
    /// Fixture: "Z" (0x5A) / "a" (0x61) / "É" (U+00C9, UTF-8: [0xC3, 0x89]).
    /// Byte order: "Z" (0x5A) < "a" (0x61) < "É" (0xC3...).
    ///
    /// This is the same fixture as DatasetStoreTests.binaryCollation_textOrdering_parity_inMemoryVsSQLite
    /// so the Postgres leg can be verified against the SQLite/InMemory results
    /// in the corpus tests.
    @Test(.freshPostgreSQLDatabase) func cCollation_textOrdering_byteOrder() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        // Insert in reverse byte order so we can verify the ORDER BY sorts them.
        let rows: [[String: TypedValue]] = [
            ["label": .text("É")],   // highest byte value (0xC3...) — inserted first
            ["label": .text("a")],   // 0x61
            ["label": .text("Z")],   // lowest byte value (0x5A) — inserted last
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "label"), direction: .ascending)],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 3)
        // COLLATE "C" on the column forces byte-order sorting:
        //   "Z" (0x5A) < "a" (0x61) < "É" (0xC3 0x89)
        // Under locale-sensitive collation (the Postgres default), "a" < "É" < "Z"
        // (or similar locale-dependent order). COLLATE "C" gives us byte order.
        #expect(results[0]["label"] == .text("Z"), "byte-order sort: Z must come first (0x5A)")
        #expect(results[1]["label"] == .text("a"), "byte-order sort: a second (0x61)")
        #expect(results[2]["label"] == .text("É"), "byte-order sort: É last (0xC3 0x89)")
    }

    /// Verify COLLATE "C" also applies to the ASCII range fixture used in
    /// DatasetStoreTests.binaryCollation_textOrdering_sqlite:
    /// "Banana" (B=0x42) < "Cherry" (C=0x43) < "apple" (a=0x61) < "date" (d=0x64).
    @Test(.freshPostgreSQLDatabase) func cCollation_textOrdering_asciiRange() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let rows: [[String: TypedValue]] = [
            ["label": .text("apple")],    // 0x61
            ["label": .text("Banana")],   // 0x42
            ["label": .text("Cherry")],   // 0x43
            ["label": .text("date")],     // 0x64
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "label"), direction: .ascending)],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 4)
        // Byte order: uppercase (B=0x42, C=0x43) before lowercase (a=0x61, d=0x64).
        // This matches SQLite BINARY collation exactly (same fixture in
        // DatasetStoreTests.binaryCollation_textOrdering_sqlite).
        #expect(results[0]["label"] == .text("Banana"))
        #expect(results[1]["label"] == .text("Cherry"))
        #expect(results[2]["label"] == .text("apple"))
        #expect(results[3]["label"] == .text("date"))
    }

    // MARK: - columnStats: float column (f64 wire rule)

    /// columnStats for a DOUBLE PRECISION column must return min/max as
    /// TypedValue.float(Double) — not .int, .text, or any other case.
    ///
    /// The f64 wire rule: min/max of a float column encode as f64 wire values
    /// in the tool-surface JSON.
    @Test(.freshPostgreSQLDatabase) func columnStats_floatColumn_f64Wire() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "measurement", type: .float, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["measurement": .float(1.5)],
            ["measurement": .float(9.25)],
            ["measurement": .float(3.14)],
            ["measurement": .null],
        ])

        let stats = try await ds.columnStats(id: id, column: "measurement")
        #expect(stats.count == 3)
        #expect(stats.nullCount == 1)
        #expect(stats.distinctCount == 3)

        // Min must be TypedValue.float(Double) — not .int, not .text.
        if case .float(let v) = stats.min {
            #expect(v == 1.5, "min must be exactly 1.5 (f64 wire rule)")
        } else {
            Issue.record("columnStats min for DOUBLE PRECISION column was \(stats.min) — expected .float(1.5)")
        }

        // Max must be TypedValue.float(Double).
        if case .float(let v) = stats.max {
            #expect(v == 9.25, "max must be exactly 9.25 (f64 wire rule)")
        } else {
            Issue.record("columnStats max for DOUBLE PRECISION column was \(stats.max) — expected .float(9.25)")
        }
    }

    // MARK: - columnStats: integer column

    @Test(.freshPostgreSQLDatabase) func columnStats_intColumn() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "age", type: .int, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["age": .int(25)],
            ["age": .int(30)],
            ["age": .int(25)],
        ])

        let stats = try await ds.columnStats(id: id, column: "age")
        #expect(stats.count == 3)
        #expect(stats.nullCount == 0)
        #expect(stats.distinctCount == 2)
        #expect(stats.min == .int(25))
        #expect(stats.max == .int(30))
    }

    // MARK: - columnStats: empty dataset

    /// An empty dataset must yield count=0, nullCount=0, distinctCount=0,
    /// min=.null, max=.null. This is the SQL MIN()/MAX() behaviour for an
    /// empty set.
    @Test(.freshPostgreSQLDatabase) func columnStats_emptyDataset() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "val", type: .int, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let stats = try await ds.columnStats(id: id, column: "val")
        #expect(stats.count == 0)
        #expect(stats.nullCount == 0)
        #expect(stats.distinctCount == 0)
        #expect(stats.min == .null)
        #expect(stats.max == .null)
    }

    // MARK: - columnStats: all-null column

    /// When every row has a null value: count=0, nullCount=rowCount,
    /// distinctCount=0, min=.null, max=.null.
    @Test(.freshPostgreSQLDatabase) func columnStats_allNulls() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "val", type: .int, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["val": .null],
            ["val": .null],
            ["val": .null],
        ])

        let stats = try await ds.columnStats(id: id, column: "val")
        #expect(stats.count == 0)
        #expect(stats.nullCount == 3)
        #expect(stats.distinctCount == 0)
        #expect(stats.min == .null)
        #expect(stats.max == .null)
    }
}
