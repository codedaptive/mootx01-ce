// PostgreSQLDatasetStore.swift
//
// PostgreSQL conformance for DatasetStore.
// Over 150 lines: the dataset backend's design notes below head this file; the class with its doc comment is 96 lines.
//
// Design notes (indexed for future agents):
//
//   TEXT COLLATION: every TEXT column in a dataset table is declared with
//   COLLATE "C" in CREATE TABLE DDL. This locks byte-order TEXT ordering for
//   ORDER BY and COUNT(DISTINCT) to match SQLite's BINARY collation default
//   and the in-memory store's byte-order string comparison. Tests assert parity with
//   non-ASCII fixture strings ("Z" / "a" / "É") so the parity harness can check them.
//
//   SYNTHETIC PRIMARY KEY: when DatasetSchema.primaryKeyColumn is nil, the
//   table receives a hidden column `__ds_pk BIGINT GENERATED ALWAYS AS IDENTITY`
//   that carries the PRIMARY KEY constraint. This column is excluded from
//   schema-driven SELECT and INSERT column lists — the SELECT list is built from
//   the cached schema (user columns only); INSERT omits it so Postgres assigns
//   sequence values automatically. When a PK column is declared, no hidden column
//   is added; the named column carries PRIMARY KEY.
//
//   SCHEMA CACHE: DatasetSchema is stored in PostgreSQLBackend.datasetSchemas
//   (actor-isolated, keyed by table name) when createDatasetTable succeeds.
//   queryDatasetRows and datasetColumnStats look it up to know column types for
//   row decoding.
//
//   SCHEMA RECOVERY (D8): on a schema-cache miss (process restart without
//   re-calling createDataset), queryDatasetRows and datasetColumnStats derive
//   the DatasetSchema from information_schema.columns + key_column_usage via
//   deriveDatasetSchema(tableName:connection:), populate the cache, and proceed correctly.
//   Fail closed (`StorageError.backendError`) only if derivation itself fails — table not found,
//   unrecognised data_type string, or SQL error. Both ports
//   behave identically: no SELECT * fallback, no silent type-hint loss.
//
//   IDENTIFIER VALIDATION: every user-supplied column name passes
//   validateSQLIdentifier (PersistenceKit core) before any DDL or
//   DML is built. ORDER BY / projection columns pass the same validator.
//   Rejection fails the whole operation — no
//   sanitize-and-continue path.
//
//   PK PRE-SORT: appendRows pre-sorts rows ascending by the declared PK column
//   before the transaction INSERT so rowid assignment tracks key order, in the
//   dataset sort order `datasetSortCompare` (PersistenceKit core,
//   PERSISTENCEKIT_SPEC I-26), the one every backend and both ports use.
//
//   TRANSACTION SEAM: appendDatasetRows acquires ONE connection from the pool,
//   runs BEGIN / INSERT... / COMMIT on it, then releases. ROLLBACK is issued
//   on any error. This is the GLK_BATCH1 pattern adapted for the pool model.
//
//   ROW DECODING: queryDatasetRows uses decodeRow (decodeRow.swift)
//   with the cached ColumnDeclaration list. decodeCell is module-internal
//   (not private) so datasetColumnStats can call it for aggregate MIN/MAX
//   decoding without duplicating the type-switch logic. Both throw
//   corruptStoredValue on a value that does not decode (PERSISTENCEKIT_SPEC
//   I-3a), never NULL.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

// MARK: - PostgreSQLDatasetStore

/// PostgreSQL conformance for `DatasetStore`.
///
/// Holds a reference to `PostgreSQLBackend` (the actor that owns the connection
/// pool, the application schema declaration, and the dataset schema cache).
/// Created by `PostgreSQLStorage.datasetStore`. Connection acquisition is
/// per-operation (not held open between calls) using the pool checkout/release
/// pattern established by `PostgreSQLBlobStore` and `PostgreSQLAuditLog`.
///
/// Mirrors `SQLiteDatasetStore` (PersistenceKitSQLite). Both produce
/// byte-identical semantics:
/// same DDL shapes, same collation locking, same PK pre-sort, same f64 wire rule.
final class PostgreSQLDatasetStore: DatasetStore, Sendable {
    let backend: PostgreSQLBackend
    private let cache: CachingRowStore?

    init(backend: PostgreSQLBackend, cache: CachingRowStore?) {
        self.backend = backend
        self.cache = cache
    }

    // MARK: createDataset

    func createDataset(
        id: UUID,
        schema: DatasetSchema,
        indexes: [DatasetIndexDeclaration]
    ) async throws {
        // Validate all user-supplied column names BEFORE touching the connection.
        // Rejection fails the whole operation — no sanitize-and-continue path.
        for col in schema.columns {
            try validateSQLIdentifier(col.name)
        }
        for idx in indexes {
            try validateSQLIdentifier(idx.column)
        }
        try await backend.createDatasetTable(id: id, schema: schema, indexes: indexes)
    }

    // MARK: appendRows

    func appendRows(id: UUID, rows: [[String: TypedValue]]) async throws {
        guard !rows.isEmpty else { return }
        // Validate column names from the first row — all rows in a dataset share
        // the same column shape (declared at createDataset time).
        if let first = rows.first {
            for key in first.keys {
                try validateSQLIdentifier(key)
            }
        }
        try await backend.appendDatasetRows(id: id, rows: rows)
        // B-14 also consumes the emitted changes, but asynchronously. Await the
        // table eviction so a keyed read immediately after append cannot be stale.
        await cache?.invalidate(table: datasetTableName(id), key: nil)
    }

    // MARK: queryRows

    func queryRows(
        id: UUID,
        predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        // Projection column names are validated by `validateProjectedColumns`
        // at the top of `queryDatasetRows`, before any connection is acquired
        // or schema is discovered, and checked against the dataset's declared
        // columns there once the schema is resolved, before the row SELECT.
        // ORDER BY column names are validated inline in `queryDatasetRows`
        // via `validateSQLIdentifier`; `renderDatasetPredicate` handles only
        // predicates.
        return try await backend.queryDatasetRows(
            id: id,
            predicate: predicate,
            orderBy: orderBy,
            limit: limit,
            offset: offset,
            columns: columns
        )
    }

    // MARK: columnStats

    func columnStats(id: UUID, column: String) async throws -> ColumnStats {
        // Validate user-supplied column name before it enters any SQL.
        try validateSQLIdentifier(column)
        return try await backend.datasetColumnStats(id: id, column: column)
    }

    // MARK: dropDataset

    func dropDataset(id: UUID) async throws {
        try await backend.dropDatasetTable(id: id)
    }
}
