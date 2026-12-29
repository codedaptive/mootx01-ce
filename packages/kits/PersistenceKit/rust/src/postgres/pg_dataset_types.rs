//! `pg_dataset_type_sql` and `pg_type_to_column_type`: dataset column types to and from PostgreSQL.

use super::*;

/// Map `ColumnType` to a PostgreSQL type fragment for dataset table DDL.
///
/// TEXT gets `COLLATE "C"` — the key Postgres-specific addition versus
/// `dataset_native_type` (which returns SQLite types). The COLLATE "C"
/// qualifier locks byte-order TEXT ordering to match SQLite BINARY collation
/// and the Rust InMemory leg's String < comparison. All other types use the
/// same PG types as the application schema emitter (`native_type`).
pub(super) fn pg_dataset_type_sql(t: ColumnType) -> &'static str {
    match t {
        ColumnType::Text => "TEXT COLLATE \"C\"",
        ColumnType::Uuid => "UUID",
        ColumnType::Bitmap | ColumnType::Int | ColumnType::Hlc => "BIGINT",
        ColumnType::Timestamp => "TIMESTAMPTZ",
        ColumnType::Float => "DOUBLE PRECISION",
        ColumnType::Bool => "BOOLEAN",
        ColumnType::Blob | ColumnType::Fingerprint => "BYTEA",
        ColumnType::Json => "JSONB",
    }
}

/// Map an `information_schema.columns.data_type` string back to a `ColumnType`.
///
/// This is the exact inverse of `pg_dataset_type_sql`. Used by
/// `recover_dataset_schema_from_pg` to re-derive a `DatasetSchema` from
/// the live Postgres catalog when the in-process cache is empty.
///
/// Mapping limits (all acceptable — DDL is only emitted by this codebase):
/// - BIGINT covers `Int`, `Bitmap`, and `Hlc` — the information_schema
///   `data_type` column does not distinguish them. Callers always receive `Int`;
///   for dataset use-cases `Int` is the correct wire choice (Bitmap and Hlc are
///   schema primitives, not dataset column types).
/// - BYTEA covers `Blob` and `Fingerprint` — same reasoning; `Blob` is returned.
/// - `COLLATE "C"` on TEXT is not surfaced in `information_schema.data_type`
///   (it appears in `collation_name` which we don't query). This is acceptable:
///   collation is a DDL attribute emitted by `pg_dataset_type_sql`; we never
///   need to re-derive it from the catalog, only the type.
/// - Unknown strings return `None` — the caller fails closed.
pub(super) fn pg_type_to_column_type(data_type: &str) -> Option<ColumnType> {
    match data_type {
        "text"                     => Some(ColumnType::Text),
        "uuid"                     => Some(ColumnType::Uuid),
        "bigint"                   => Some(ColumnType::Int),
        "timestamp with time zone" => Some(ColumnType::Timestamp),
        "double precision"         => Some(ColumnType::Float),
        "boolean"                  => Some(ColumnType::Bool),
        "bytea"                    => Some(ColumnType::Blob),
        "jsonb"                    => Some(ColumnType::Json),
        _                          => None,
    }
}
