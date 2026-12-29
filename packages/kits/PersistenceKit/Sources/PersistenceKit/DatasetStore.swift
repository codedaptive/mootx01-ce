// DatasetStore.swift
//
// Typed row I/O for user-defined dataset tables.
//
// Alongside RowStore and BlobStore this is the third shaped surface on
// Storage (MX-TABULAR spec §1). Each dataset owns one backend table whose
// name is `ds_<uuid-no-hyphens>`. The estate handle (belief lifecycle,
// bitmaps, provenance) is held by LocusKit; this file owns only
// the backend row surface.
//
// Key design decisions documented here so future agents do not re-derive them:
//
//   TABLE NAMING: `ds_` + UUID hex with hyphens stripped. The `ds_` prefix
//   satisfies the first-character letter rule; hex digits (a-f, 0-9) satisfy
//   subsequent-character rules. The name passes `validateSQLIdentifier` and is
//   quoted through `SQLQuoting.identifier` at every SQL site like any other
//   table name. Names are generated internally — only column names are
//   user-supplied.
//
//   COLUMN IDENTIFIER VALIDATION: User-supplied column names (from
//   moot_file_dataset and CSV headers) become SQL identifiers in CREATE TABLE,
//   CREATE INDEX, SELECT, INSERT, and aggregate DDL/DML. Every column name
//   passes `validateSQLIdentifier` before any DDL or DML is built.
//   Rejected names fail the whole operation with `StorageError.invalidIdentifier`
//   — there is no sanitize-and-continue path.
//
//   COLLATION DISCIPLINE: TEXT column ordering (ORDER BY) and distinct-count
//   use byte order — SQLite BINARY collation (the default; never overridden by
//   dataset DDL), Postgres COLLATE "C" on dataset TEXT columns
//   (PostgreSQLDatasetStore). Every backend returns the same order, and the
//   parity harness verifies it with non-ASCII fixture strings.
//   Locale-aware ordering is a v2 question. Tests MUST assert byte-order results
//   with non-ASCII fixture strings to make parity decidable (spec §Parity law).
//
//   PK PRE-SORT: appendRows pre-sorts by the declared primary-key column before
//   insertion so rowid assignment tracks key order. When no PK is declared the
//   backend synthetic key (SQLite rowid) is used and no pre-sort applies.
//
//   FLOAT DISCIPLINE: columnStats min/max for REAL columns returns
//   `TypedValue.float(Double)` (f64) — never f32 — so every backend emits
//   identical JSON text on the tool surface.
//
//   THROWING ACCESSOR SHAPE: `Storage.datasetStore` is `var … { get throws }`
//   A plain non-throwing var would require all conformers to provide a
//   value; the throwing shape lets the protocol-extension default throw
//   `featureGated("datasetStore")` so third-party Storage conformers keep
//   compiling without change.

import Foundation

/// Typed row I/O for user-defined dataset tables.
///
/// Sits alongside `RowStore` and `BlobStore` on the `Storage` protocol.
/// Each dataset owns one backing table (`ds_<uuid-no-hyphens>`); the estate
/// handle lives in LocusKit. Column names are
/// user-supplied and always pass `validateSQLIdentifier` —
/// rejection fails the whole operation with `StorageError.invalidIdentifier`,
/// with no sanitize-and-continue path.
///
/// Reuses `StoragePredicate`, `OrderClause`, and `TypedValue` — no new
/// query language.
public protocol DatasetStore: Sendable {

    /// Create the backing table for dataset `id` from `schema` and declare
    /// `indexes`.
    ///
    /// - Idempotent: `CREATE TABLE IF NOT EXISTS` semantics on backends that
    ///   support it (SQLite, InMemory). Calling twice on the same id is a no-op.
    /// - Every column name in `schema.columns` and every `indexes[n].column`
    ///   passes `validateSQLIdentifier` before any DDL; an invalid
    ///   name throws `StorageError.invalidIdentifier` and aborts the operation.
    func createDataset(
        id: UUID,
        schema: DatasetSchema,
        indexes: [DatasetIndexDeclaration]
    ) async throws

    /// Bulk-insert `rows` into the dataset backing table.
    ///
    /// - When `schema.primaryKeyColumn` was declared at `createDataset` time,
    ///   rows are pre-sorted ascending by that column before insertion so rowid
    ///   assignment tracks key order (performance optimization).
    /// - All rows land in one transaction: the backend's own transaction when
    ///   none is open, a nested level inside the caller's transaction when
    ///   the caller has one open. A write from another task's open transaction
    ///   waits for it to end (PERSISTENCEKIT_SPEC B-2a).
    /// - Column names in each row dict are user-supplied and validated before
    ///   any DML; an invalid name throws `StorageError.invalidIdentifier`.
    func appendRows(id: UUID, rows: [[String: TypedValue]]) async throws

    /// Column-projecting predicate query over dataset rows.
    ///
    /// Delegates to the backend's existing predicate and projection machinery —
    /// no new query language. `columns` is a projection list; `nil` and an
    /// empty list return all columns (S-171). A non-empty `columns` that names a
    /// column the dataset does not declare fails the whole read with
    /// `StorageError.undeclaredColumn` (S-190), on every backend, and a
    /// malformed name fails as `invalidIdentifier`; both are decided before any
    /// row is read.
    ///
    /// TEXT ordering uses BINARY collation (byte order), which is SQLite's
    /// default. Dataset DDL never overrides collation. Tests assert byte-order
    /// results with non-ASCII fixture strings so a backend that orders differently is caught.
    func queryRows(
        id: UUID,
        predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow]

    /// Per-column aggregate statistics for the named column.
    ///
    /// Computed in SQL: `COUNT`, `COUNT(DISTINCT …)`, `MIN`, `MAX`, NULL count.
    /// Float values for REAL columns are `TypedValue.float(Double)` (f64 only)
    /// to guarantee identical JSON text across backends.
    func columnStats(id: UUID, column: String) async throws -> ColumnStats

    /// Drop the dataset's backing table.
    ///
    /// Uses `DROP TABLE IF EXISTS` semantics — a no-op if the table does not
    /// exist. The caller is responsible for the estate handle tombstone
    /// (LocusKit); this method touches only the backend table.
    func dropDataset(id: UUID) async throws
}
