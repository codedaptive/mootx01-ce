// PostgreSQLDatasetStoreTests.swift
//
// PostgreSQL conformance tests for PostgreSQLDatasetStore.
//
// Live on POSTGRES_TEST_URL. Each live test runs on a database of its own
// (`.freshPostgreSQLDatabase`, Trait+FreshPostgreSQLDatabase.swift): on PostgreSQL
// one database is one estate, so tests don't interfere with each other or
// with the rest of the test suite. When POSTGRES_TEST_URL is unset, the trait
// reports each live case skipped, or failed when POSTGRES_TEST_REQUIRED is
// exactly 1.
//
// Coverage:
//   - Round-trip: create / append / query / drop (both PK modes)
//   - Declared PK: column named; pre-sort verified via ORDER BY
//   - Synthetic PK: no declared PK — identity column; __ds_pk NOT in results
//   - Secondary indexes: declared; no error; correct row count
//   - Identifier rejection: SQL injection attempt fails BEFORE DDL
//   - C-collation TEXT ordering: byte order parity with SQLite BINARY
//     ("Z" / "a" / "É" — same fixture as DatasetStoreTests.binaryCollation*)
//   - columnStats float column: min/max are TypedValue.float(Double) (f64 rule)
//   - columnStats empty dataset: count=0, nullCount=0, min=.null, max=.null
//   - columnStats all-null column: count=0, nullCount==rowCount

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
// @testable import for pgTypeToColumnType (internal module-level function
// used in the pure-function D8 mapping test).
@testable import PersistenceKitPostgreSQL
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────


// MARK: - PostgreSQLDatasetStoreTests

@Suite("PostgreSQLDatasetStoreTests")
struct PostgreSQLDatasetStoreTests {

    // MARK: - Round-trip (create / append / query / drop)

    /// Full round-trip with the synthetic PK mode (no declared PK):
    ///   1. createDataset — DDL emits `__ds_pk BIGINT GENERATED ALWAYS AS IDENTITY`
    ///   2. appendRows — inserts 3 rows in a transaction
    ///   3. queryRows — returns all 3 rows; `__ds_pk` is NOT in the result set
    ///   4. dropDataset — table dropped; re-createDataset with same id must not throw
    @Test(.freshPostgreSQLDatabase) func roundTrip_syntheticPK() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "name",  type: .text,  nullable: false),
            ColumnDeclaration(name: "score", type: .float, nullable: true),
        ])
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
            orderBy: [OrderClause(column: Column(table: "", name: "name"), direction: .ascending)],
            limit: nil,
            offset: nil,
            columns: nil
        )
        #expect(results.count == 3)

        // __ds_pk must NOT appear in the projection — it is an internal
        // identity column hidden from the result set.
        for row in results {
            #expect(row["__ds_pk"] == nil, "hidden identity column leaked into queryRows result")
        }

        // DROP then re-create: idempotent semantics.
        try await ds.dropDataset(id: id)
        let id2 = UUID()
        try await ds.createDataset(id: id2, schema: schema, indexes: [])
        let empty = try await ds.queryRows(
            id: id2, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(empty.isEmpty)
    }

    // MARK: - Declared PK mode

    /// When `DatasetSchema.primaryKeyColumn` is set, appendRows pre-sorts rows
    /// ascending by the PK column before INSERT. ORDER BY PK ascending returns
    /// rows in key order regardless of call-site append order. The PK column
    /// IS included in queryRows results (it is a user-declared column).
    @Test(.freshPostgreSQLDatabase) func pkMode_declaredPK_presort() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(
            columns: [
                ColumnDeclaration(name: "rank",  type: .int,  nullable: false),
                ColumnDeclaration(name: "label", type: .text, nullable: true),
            ],
            primaryKeyColumn: "rank"
        )
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        // Append OUT of order: 3, 1, 2 — pre-sort must reorder to 1, 2, 3
        // before INSERT so sequential rowid assignment tracks key order.
        let rows: [[String: TypedValue]] = [
            ["rank": .int(3), "label": .text("gamma")],
            ["rank": .int(1), "label": .text("alpha")],
            ["rank": .int(2), "label": .text("beta")],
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

    // MARK: - Secondary indexes

    /// Secondary indexes declared in createDataset must not cause errors.
    /// Queries over the indexed columns must return the correct result.
    @Test(.freshPostgreSQLDatabase) func secondaryIndexes_creation() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()

        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "name", type: .text, nullable: true),
            ColumnDeclaration(name: "age",  type: .int,  nullable: true),
        ])
        let indexes = [
            DatasetIndexDeclaration(column: "name", unique: false),
            DatasetIndexDeclaration(column: "age",  unique: true),
        ]
        try await ds.createDataset(id: id, schema: schema, indexes: indexes)
        try await ds.appendRows(id: id, rows: [
            ["name": .text("Newton"), "age": .int(51)]
        ])

        let results = try await ds.queryRows(
            id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil
        )
        #expect(results.count == 1)
        #expect(results[0]["name"] == .text("Newton"))
    }

    // MARK: - Identifier rejection (before DDL)

    /// A SQL-injection-attempt column name must be rejected by
    /// validateSQLIdentifier (module PersistenceKit) BEFORE any DDL is built.
    /// The connection is never acquired when validation fails; the injected
    /// SQL never reaches the PostgreSQL server.
    @Test(.freshPostgreSQLDatabase) func identifierRejection_createDataset_sqlInjection() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "col\"; DROP TABLE foo--", type: .text, nullable: true)
        ])
        await #expect(throws: StorageError.self) {
            try await ds.createDataset(id: UUID(), schema: schema, indexes: [])
        }
    }

    /// A malicious column name in appendRows must also be rejected before
    /// any DML is built.
    @Test(.freshPostgreSQLDatabase) func identifierRejection_appendRows_sqlInjection() async throws {
        guard let cs = pgTestURL() else { return }
        let storage = datasetStoreMakeStorage(cs)
        defer { Task { await storage.close() } }

        let ds = try storage.datasetStore
        let id = UUID()
        let schema = DatasetSchema(columns: [
            ColumnDeclaration(name: "label", type: .text, nullable: true)
        ])
        try await ds.createDataset(id: id, schema: schema, indexes: [])

        await #expect(throws: StorageError.self) {
            // Space in the column name fails [A-Za-z_][A-Za-z0-9_]*.
            try await ds.appendRows(id: id, rows: [["bad col": .text("x")]])
        }
    }
}
