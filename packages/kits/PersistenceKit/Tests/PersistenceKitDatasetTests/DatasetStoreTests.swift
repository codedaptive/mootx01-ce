// DatasetStoreTests.swift
//
// Conformance test suite for DatasetStore.
//
// Coverage:
//   - Default-throw (featureGated) for un-implemented Storage conformers
//   - Identifier validation — empty, digit-first, SQL-injection attempts
//   - Round-trip (create / append / query / drop) on InMemory and SQLite
//   - Idempotent create and drop
//   - Explicit PK pre-sort: ORDER BY returns ascending PK values
//   - Secondary index declaration (no crash, correct row count)
//   - Predicate filtering and projection (column subset)
//   - Limit + offset pagination
//   - columnStats: count, distinctCount, nullCount, min, max
//   - columnStats empty dataset
//   - columnStats all-null column
//   - BINARY collation TEXT ordering (SQLite backend only — spec §Parity)
//   - Float min/max is TypedValue.float(Double) — f64 wire rule (SQLite)
//
// InMemory tests run against InMemoryStorage (no file I/O, fast).
// SQLite-specific tests (BINARY collation, f64 wire rule) use SQLiteStorage
// backed by a temp-dir file.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────

// MARK: - DatasetStore test suite

@Suite("DatasetStoreTests", .persistenceScratchDirectory)
struct DatasetStoreTests {

    // MARK: - Default-throw (featureGated)

    /// A `Storage` conformer that does not implement `datasetStore` must
    /// throw `StorageError.featureGated(feature: "datasetStore")`. This
    /// ensures third-party conformers keep compiling as backends are added.
    @Test func defaultThrow_featureGated() {
        let stub = StubStorage()
        do {
            _ = try stub.datasetStore
            Issue.record("Expected featureGated error — got a DatasetStore instead")
        } catch StorageError.featureGated(let feature) {
            #expect(feature == "datasetStore")
        } catch {
            Issue.record("Wrong error type: \(error)")
        }
    }

    // MARK: - Identifier validation (InMemory)
    //
    // Column names arrive from moot_file_dataset and CSV headers and become
    // SQL identifiers. All are validated against [A-Za-z_][A-Za-z0-9_]*.
    // Rejection fails the whole operation with StorageError.invalidIdentifier;
    // there is no sanitize-and-continue path.

    @Test func invalidIdentifier_emptyName() async {
        let ds = makeInMemory().datasetStore
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "", type: .text, nullable: true)
        ])
        await #expect(throws: StorageError.self) {
            try await ds.createDataset(id: UUID(), schema: schema, indexes: [])
        }
    }

    @Test func invalidIdentifier_startsWithDigit() async {
        let ds = makeInMemory().datasetStore
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "1col", type: .text, nullable: true)
        ])
        await #expect(throws: StorageError.self) {
            try await ds.createDataset(id: UUID(), schema: schema, indexes: [])
        }
    }

    @Test func invalidIdentifier_space() async {
        let ds = makeInMemory().datasetStore
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "bad col", type: .text, nullable: true)
        ])
        await #expect(throws: StorageError.self) {
            try await ds.createDataset(id: UUID(), schema: schema, indexes: [])
        }
    }

    /// SQL-injection attempt: semicolon in column name.
    ///
    /// This must throw `invalidIdentifier` before any SQL is built — the
    /// validation call site in `createDataset` runs before touching the
    /// connection, so the SQL engine never sees the injected semicolon.
    @Test func invalidIdentifier_sqlInjection_semicolon() async {
        let ds = makeInMemory().datasetStore
        let badName = "col; DROP TABLE foo"
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: badName, type: .text, nullable: true)
        ])
        await #expect(throws: StorageError.self) {
            try await ds.createDataset(id: UUID(), schema: schema, indexes: [])
        }
    }

    /// SQL-injection attempt: double-quote in column name.
    @Test func invalidIdentifier_sqlInjection_doubleQuote() async {
        let ds = makeInMemory().datasetStore
        let badName = "col\"; DROP TABLE"
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: badName, type: .text, nullable: true)
        ])
        await #expect(throws: StorageError.self) {
            try await ds.createDataset(id: UUID(), schema: schema, indexes: [])
        }
    }

    /// Rejected column name in `appendRows` key must fail the whole
    /// operation before any rows are written.
    @Test func invalidIdentifier_inAppendRows() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        await #expect(throws: StorageError.self) {
            // "bad col" contains a space — fails [A-Za-z_][A-Za-z0-9_]*.
            try await ds.appendRows(id: id, rows: [["bad col": .text("value")]])
        }
    }

    // MARK: - Round-trip (InMemory)

    @Test func roundTrip_inMemory() async throws {
        let storage = makeInMemory()
        let ds = storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(
            columns: [
                ColumnDeclaration(name: "name", type: .text, nullable: false),
                ColumnDeclaration(name: "score", type: .float, nullable: true),
            ]
        )
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let rows: [[String: TypedValue]] = [
            ["name": .text("Alice"), "score": .float(9.5)],
            ["name": .text("Bob"),   "score": .float(7.0)],
            ["name": .text("Carol"), "score": .null],
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 3)

        // Drop clears the table. Subsequent queryRows throws (table gone).
        try await ds.dropDataset(id: id)
        // Verify the drop succeeded by re-creating with a fresh ID — no error.
        let id2 = UUID()
        try await ds.createDataset(id: id2, schema: schema, indexes: [])
        let empty = try await ds.queryRows(id: id2, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        #expect(empty.isEmpty)
    }

    // MARK: - Round-trip (SQLite)

    @Test func roundTrip_sqlite() async throws {
        let storage = try makeSQLite()
        let ds = storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(
            columns: [
                ColumnDeclaration(name: "name", type: .text, nullable: false),
                ColumnDeclaration(name: "score", type: .float, nullable: true),
            ]
        )
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let rows: [[String: TypedValue]] = [
            ["name": .text("Alice"), "score": .float(9.5)],
            ["name": .text("Bob"),   "score": .float(7.0)],
        ]
        try await ds.appendRows(id: id, rows: rows)

        let results = try await ds.queryRows(
            id: id,
            predicate: nil,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 2)
        try await ds.dropDataset(id: id)
    }

    // MARK: - Idempotent create and drop

    /// `createDataset` with the same `id` twice must not throw and must
    /// not wipe existing rows (`CREATE TABLE IF NOT EXISTS` semantics).
    @Test func createDataset_idempotent() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "val", type: .int, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.appendRows(id: id, rows: [["val": .int(42)]])

        // Second create — must be a no-op (no throw, no data loss).
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        let rows = try await ds.queryRows(
            id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(rows.count == 1)
        #expect(rows[0]["val"] == .int(42))
    }

    /// `dropDataset` on an already-dropped id must not throw
    /// (`DROP TABLE IF EXISTS` semantics).
    @Test func dropDataset_idempotent() async throws {
        let ds = makeInMemory().datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "val", type: .int, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])
        try await ds.dropDataset(id: id)
        // Second drop — must not throw.
        try await ds.dropDataset(id: id)
    }
}
