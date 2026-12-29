// datasetPGTypeSQL.swift
//
// Dataset column type to PostgreSQL DDL type.

import PersistenceKit

// MARK: - Dataset-specific PostgreSQL type mapping

/// Map `ColumnType` to a PostgreSQL DDL type fragment for dataset table columns.
///
/// TEXT columns carry `COLLATE "C"` — the key Postgres-specific addition versus
/// `PostgreSQLSchemaEmitter.typeSQL`. This locks byte-order TEXT ordering to
/// match SQLite's BINARY collation default so ORDER BY on TEXT columns produces
/// identical results across backends. All other types follow the same mapping
/// as `PostgreSQLSchemaEmitter.typeSQL`.
///
/// Module-level free function in `PersistenceKitPostgreSQL` (not a case on
/// `PostgreSQLSchemaEmitter`) to keep the dataset-specific divergence isolated
/// and visible to future agents. The divergence: collation lock on TEXT.
func datasetPGTypeSQL(_ t: ColumnType) -> String {
    switch t {
    // TEXT with COLLATE "C" — byte-order parity with SQLite BINARY collation.
    case .text:        return "TEXT COLLATE \"C\""
    // All other types identical to PostgreSQLSchemaEmitter.typeSQL.
    case .uuid:        return "UUID"
    case .bitmap, .int: return "BIGINT"
    case .timestamp:   return "TIMESTAMPTZ"
    case .float:       return "DOUBLE PRECISION"
    case .bool:        return "BOOLEAN"
    case .blob:        return "BYTEA"
    case .json:        return "JSONB"
    case .hlc:         return "BIGINT"
    case .fingerprint: return "BYTEA"
    }
}
