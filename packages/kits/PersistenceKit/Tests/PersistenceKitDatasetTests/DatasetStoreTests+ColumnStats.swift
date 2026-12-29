// DatasetStoreTests+ColumnStats.swift

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension DatasetStoreTests {
    // MARK: - columnStats (InMemory)

    /// Verify count, nullCount, distinctCount, min, max for a float column.
    @Test func columnStats_floatColumn_inMemory() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "score", type: .float, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        let rows: [[String: TypedValue]] = [
            ["score": .float(1.0)],
            ["score": .float(3.0)],
            ["score": .float(2.0)],
            ["score": .float(3.0)],   // duplicate — tests distinctCount
            ["score": .null],          // null — tests nullCount
        ]
        try await ds.appendRows(id: id, rows: rows)
        let stats = try await ds.columnStats(id: id, column: "score")
        #expect(stats.count == 4)
        #expect(stats.nullCount == 1)
        #expect(stats.distinctCount == 3)  // 1.0, 2.0, 3.0
        #expect(stats.min == .float(1.0))
        #expect(stats.max == .float(3.0))
    }

    /// Verify stats for an int column.
    @Test func columnStats_intColumn_inMemory() async throws {
        let ds = makeInMemory().datasetStore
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

    /// For an empty dataset table, all aggregates must be 0 or .null.
    @Test func columnStats_emptyDataset() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "val", type: .int, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        // No rows appended.
        let stats = try await ds.columnStats(id: id, column: "val")
        #expect(stats.count == 0)
        #expect(stats.nullCount == 0)
        #expect(stats.distinctCount == 0)
        #expect(stats.min == .null)
        #expect(stats.max == .null)
    }

    /// When every row has a null value, count == 0, nullCount == rowCount,
    /// min == .null, max == .null.
    @Test func columnStats_allNulls() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "val", type: .int, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["val": .null],
            ["val": .null],
        ])
        let stats = try await ds.columnStats(id: id, column: "val")
        #expect(stats.count == 0)
        #expect(stats.nullCount == 2)
        #expect(stats.distinctCount == 0)
        #expect(stats.min == .null)
        #expect(stats.max == .null)
    }

    // MARK: - f64 wire rule: REAL columnStats min/max (SQLite backend)
    //
    // SQLite REAL columns return SQLITE_FLOAT → TypedValue.float(Double).
    // The f64-only cross-leg wire rule requires that min/max for a REAL
    // column is `.float(Double)`, never `.int` or any other case.
    @Test func columnStats_floatIsDouble_sqlite() async throws {
        let storage = try makeSQLite()
        let ds = storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "measurement", type: .float, nullable: false)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [
            ["measurement": .float(1.5)],
            ["measurement": .float(9.25)],
        ])
        let stats = try await ds.columnStats(id: id, column: "measurement")

        // Min must be .float(Double) — not .int, .text, or any other case.
        if case .float(let v) = stats.min {
            #expect(v == 1.5, "REAL min must be exactly 1.5 (f64)")
        } else {
            Issue.record("columnStats min for REAL column was \(stats.min) — expected .float(1.5)")
        }

        // Max must be .float(Double).
        if case .float(let v) = stats.max {
            #expect(v == 9.25, "REAL max must be exactly 9.25 (f64)")
        } else {
            Issue.record("columnStats max for REAL column was \(stats.max) — expected .float(9.25)")
        }
    }
}
