//! The PostgreSQL type names of a `ColumnType`, the timestamp bind and the parameter references.

use super::*;

/// The TIMESTAMPTZ a `TypedValue::Timestamp(ms)` binds as: the shared write
/// rule (PERSISTENCEKIT_SPEC I-3, `timestamp::clamp_round_trip_ms`) applied
/// first, so PostgreSQL stores exactly the instant SQLite would write as text,
/// with the same 0001-01-01 floor and 9999-12-31T23:59:59.999Z ceiling. chrono is proleptic Gregorian, and within
/// the clamp bounds `from_timestamp_millis` always succeeds; the epoch
/// fallback is unreachable and only keeps the function total.
pub(super) fn timestamp_param(ms: i64) -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp_millis(clamp_round_trip_ms(ms))
        .unwrap_or(DateTime::<Utc>::UNIX_EPOCH)
}

pub(super) fn param_refs(params: &[PgParam]) -> Vec<&(dyn ToSql + Sync)> {
    params.iter().map(|p| p.as_ref()).collect()
}

pub(super) fn native_type(t: ColumnType) -> &'static str {
    match t {
        ColumnType::Uuid => "UUID",
        ColumnType::Bitmap | ColumnType::Int | ColumnType::Hlc => "BIGINT",
        ColumnType::Text => "TEXT",
        ColumnType::Timestamp => "TIMESTAMPTZ",
        ColumnType::Float => "DOUBLE PRECISION",
        ColumnType::Bool => "BOOLEAN",
        ColumnType::Blob | ColumnType::Fingerprint => "BYTEA",
        ColumnType::Json => "JSONB",
    }
}

/// PostgreSQL's `format_type` spelling for each type emitted by our DDL.
/// Aliases such as TIMESTAMPTZ have a different catalog spelling.
pub(super) fn catalog_type_name(t: ColumnType) -> &'static str {
    match t {
        ColumnType::Uuid => "uuid",
        ColumnType::Bitmap | ColumnType::Int | ColumnType::Hlc => "bigint",
        ColumnType::Text => "text",
        ColumnType::Timestamp => "timestamp with time zone",
        ColumnType::Float => "double precision",
        ColumnType::Bool => "boolean",
        ColumnType::Blob | ColumnType::Fingerprint => "bytea",
        ColumnType::Json => "jsonb",
    }
}
