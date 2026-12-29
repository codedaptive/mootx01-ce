// SQLiteDatasetStore.swift
//
// SQLite conformance for DatasetStore.
//
// Design notes:
//
//   TABLE DDL: dataset columns are emitted using `SQLiteSchema.nativeType` —
//   the same type mapping used for LocusKit schema tables. No explicit
//   COLLATE clause is added to TEXT columns; SQLite's BINARY collation (the
//   default) is intentionally preserved so TEXT ordering is byte order.
//
//   IDENTIFIER VALIDATION: all user-supplied column names pass
//   `validateSQLIdentifier` (from PersistenceKit core) before any
//   DDL or DML is built. The validation call site in createDataset happens
//   BEFORE the connection is touched; an invalid name never reaches the SQL
//   engine. The row paths in SQLiteBackend validate again at the INSERT
//   level, but the early validation gives callers a cleaner
//   `invalidIdentifier` error rather than a backend error.
//
//   PROJECTION CHECK: queryRows with a non-empty column list runs
//   `validateProjectedColumns` against the table's catalog columns (PRAGMA
//   table_info), so a projected name the dataset does not carry fails with
//   `undeclaredColumn` (S-190) before the row SELECT runs. The store checks
//   identifiers first; one backend actor call then discovers the catalog
//   columns, checks the declaration, and reads rows.
//
//   PK COLUMN RECOVERY: appendRows recovers the declared PK column via
//   `PRAGMA table_info` to pre-sort rows before bulk insert. PRAGMA table_info
//   returns one row per column; column index 5 (`pk`) is non-zero for PK
//   columns. Using PRAGMA (rather than caching the schema in a metadata table)
//   keeps the implementation simple and stateless.
//
//   TRANSACTION SEAM: an empty appendRows checks the open phase and returns
//   without a gated write or transaction. A non-empty append validates the
//   first row's keys, then runs `appendDatasetRows` in one `gatedWrite` step.
//   Its inserts use `inOneStepTransaction`: BEGIN IMMEDIATE..COMMIT in one
//   synchronous actor step, or a SAVEPOINT inside the caller's own open
//   transaction. Another task's open transaction holds it until it ends.
//   createDataset and dropDataset are DDL writes and take the same gate.
//
//   COLUMN STATS QUERY: a single SELECT with COUNT, COUNT(DISTINCT …), MIN,
//   MAX, and a CASE-based null count. REAL column MIN/MAX returns
//   SQLITE_FLOAT → `TypedValue.float(Double)` — never Float32 (f64 wire rule).

import Foundation
import SQLCipher
import PersistenceKit

// MARK: - SQLiteDatasetStore

/// SQLite conformance for `DatasetStore`.
///
/// Holds a reference to `SQLiteBackend`, the actor that serializes all SQLite
/// operations. Every dataset write goes through `SQLiteBackend.gatedWrite`
/// except an empty append, which only checks the open phase.
final class SQLiteDatasetStore: DatasetStore, Sendable {
    let backend: SQLiteBackend

    init(backend: SQLiteBackend) {
        self.backend = backend
    }

    // MARK: - createDataset

    func createDataset(
        id: UUID,
        schema: DatasetSchema,
        indexes: [DatasetIndexDeclaration]
    ) async throws {
        // Validate ALL user-supplied column names before touching the connection.
        // Rejection fails the whole operation; no sanitize-and-continue path.
        for col in schema.columns {
            try validateSQLIdentifier(col.name)
        }
        for idx in indexes {
            try validateSQLIdentifier(idx.column)
        }
        try await backend.gatedWrite { backend in
            try backend.createDatasetTable(id: id, schema: schema, indexes: indexes)
        }
    }

    // MARK: - appendRows

    func appendRows(id: UUID, rows: [[String: TypedValue]]) async throws {
        guard !rows.isEmpty else {
            try await backend.refuseWriteBeforeActivation(operation: "a write")
            return
        }
        // Validate column names from the first row (all rows in a dataset share
        // the same column shape, declared at createDataset time).
        if let first = rows.first {
            for key in first.keys {
                try validateSQLIdentifier(key)
            }
        }
        try await backend.gatedWrite { backend in try backend.appendDatasetRows(id: id, rows: rows) }
    }

    // MARK: - queryRows

    func queryRows(
        id: UUID,
        predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        let tableName = datasetTableName(id)
        // A dataset table is not in the backend's retained declarations. For a
        // non-empty projection, check identifier syntax first (S-190, contract
        // C2), before the backend call discovers the table's catalog columns.
        // That call checks the declared set and then reads rows; an undeclared
        // name fails with `undeclaredColumn` (S-190) before the row SELECT.
        // An empty or nil list is a full read (S-171) and skips both checks.
        // An absent table has no declared set (nil), so the declared-set check
        // passes and the row SELECT supplies the error.
        if let columns, !columns.isEmpty {
            try validateProjectedColumns(table: tableName, columns: columns, declared: nil)
        }
        // Discover and check catalog columns, then read rows in one isolated
        // call so another operation on this backend cannot drop or create the
        // table between check and read.
        return try await backend.queryDatasetRows(
            table: tableName,
            where: predicate,
            orderBy: orderBy,
            limit: limit,
            offset: offset,
            columns: columns
        )
    }

    // MARK: - columnStats

    func columnStats(id: UUID, column: String) async throws -> ColumnStats {
        // Validate user-supplied column name before it enters any SQL.
        try validateSQLIdentifier(column)
        return try await backend.datasetColumnStats(id: id, column: column)
    }

    // MARK: - dropDataset

    func dropDataset(id: UUID) async throws {
        try await backend.gatedWrite { backend in try backend.dropDatasetTable(id: id) }
    }
}
