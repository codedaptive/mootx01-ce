// pgTypeToColumnType.swift
//
// PostgreSQL catalog data_type to dataset column type.

import PersistenceKit

/// Map an `information_schema.columns.data_type` string back to a `ColumnType`.
///
/// Exact inverse of `datasetPGTypeSQL`. Used by `PostgreSQLBackend.deriveDatasetSchema`
/// (D8) to rebuild `DatasetSchema` from the live Postgres catalog when the in-process
/// cache is empty after a process restart.
///
/// Mapping limits (all acceptable — DDL is only emitted by this codebase):
/// - BIGINT covers `.int`, `.bitmap`, and `.hlc` — information_schema does not
///   distinguish them. `.int` is returned; dataset callers use Int for arithmetic columns.
/// - BYTEA covers `.blob` and `.fingerprint` — same reasoning; `.blob` is returned.
/// - `COLLATE "C"` on TEXT is not in `information_schema.data_type` (it appears in
///   `collation_name`); acceptable because collation is a DDL attribute emitted only
///   by us — we never need to re-derive it from the catalog.
/// - Unknown strings return `nil` — the caller throws `StorageError.backendError` (fail-closed).
///
/// Module-internal (not private) so `PostgreSQLDatasetStoreTests` can exercise the
/// pure mapping function without a live server.
func pgTypeToColumnType(_ dataType: String) -> ColumnType? {
    switch dataType.lowercased() {
    case "text":                     return .text
    case "uuid":                     return .uuid
    case "bigint":                   return .int
    case "timestamp with time zone": return .timestamp
    case "double precision":         return .float
    case "boolean":                  return .bool
    case "bytea":                    return .blob
    case "jsonb":                    return .json
    default:                         return nil
    }
}
