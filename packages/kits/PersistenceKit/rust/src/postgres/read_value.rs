//! `read_value`, `read_cell` and `read_count`: decoding result-row cells.

use super::*;

pub(super) const READ_FAILED_PREFIX: &str = "postgres read failed: ";

/// Decode one column of a result row into a `TypedValue` by its declared
/// `ColumnType` (`None`, a column the schema does not declare, reads as
/// BIGINT). SQL NULL is `Null`. Any other failure, a server type the declared
/// type cannot decode or a value that does not decode, is
/// `StorageError::CorruptStoredValue` naming the table and column, never
/// `Null`: NULL carries meaning (a grant whose `revoked_at` is NULL is live,
/// GENIUSLOCUSKIT_SPEC I-9a), so an unreadable value must not take it
/// (PERSISTENCEKIT_SPEC I-3a). Every PostgreSQL read uses it: row and
/// transaction reads, dataset rows and column statistics, and the inventory
/// snapshot. JSON decodes from its text (`JsonText`) to `Json`; a fingerprint
/// decodes through `Fingerprint256::from_wire_bytes` (SPEC B-21), and bytes
/// that are not 32 long are corrupt. The error text carries the driver's
/// message with SQLSTATE 22/23 text withheld (`pg_err_text`), never the
/// value; the one exception is a timestamp outside 0001-9999, whose text
/// names the stored value (`timestamp_out_of_range_text`).
pub(super) fn read_value(
    row: &postgres::Row,
    idx: usize,
    kit: Option<ColumnType>,
    table: &str,
    column: &str,
) -> StorageResult<TypedValue> {
    let corrupt = |detail: String| StorageError::CorruptStoredValue {
        table: table.to_owned(),
        column: column.to_owned(),
        stored_text: format!("{READ_FAILED_PREFIX}{detail}"),
    };
    macro_rules! optional {
        ($type:ty) => {
            row.try_get::<_, Option<$type>>(idx).map_err(|error| corrupt(pg_err_text(&error)))?
        };
    }
    Ok(match kit {
        Some(ColumnType::Uuid) => optional!(Uuid).map(TypedValue::Uuid).unwrap_or(TypedValue::Null),
        // Timestamp is epoch MILLISECONDS: the stored microseconds floored,
        // the floor `parse_iso8601` applies to fraction digits, and refused
        // outside 0001-9999, never clamped (PERSISTENCEKIT_SPEC I-3). Pinned by
        // tests/postgres_timestamp_exact.rs and tests/postgres_timestamp_range.rs.
        Some(ColumnType::Timestamp) => match optional!(PgTimestampMicros) {
            None => TypedValue::Null,
            Some(PgTimestampMicros(micros)) => TypedValue::Timestamp(
                timestamp_millis_in_range(micros).ok_or_else(|| corrupt(timestamp_out_of_range_text(micros)))?,
            ),
        },
        Some(ColumnType::Bool) => optional!(bool).map(TypedValue::Bool).unwrap_or(TypedValue::Null),
        Some(ColumnType::Float) => optional!(f64).map(TypedValue::Float).unwrap_or(TypedValue::Null),
        Some(ColumnType::Text) => optional!(String).map(TypedValue::Text).unwrap_or(TypedValue::Null),
        Some(ColumnType::Blob) => optional!(Vec<u8>).map(TypedValue::Blob).unwrap_or(TypedValue::Null),
        Some(ColumnType::Json) => optional!(JsonText)
            .map(|value| TypedValue::Json(value.0.into_bytes()))
            .unwrap_or(TypedValue::Null),
        Some(ColumnType::Fingerprint) => match optional!(Vec<u8>) {
            None => TypedValue::Null,
            Some(bytes) => substrate_types::fingerprint256::Fingerprint256::from_wire_bytes(&bytes)
                .map(TypedValue::Fingerprint)
                .map_err(|_| corrupt(format!("fingerprint is {} bytes, not 32", bytes.len())))?,
        },
        Some(ColumnType::Bitmap) => optional!(i64).map(TypedValue::Bitmap).unwrap_or(TypedValue::Null),
        Some(ColumnType::Hlc) => optional!(i64)
            .map(|value| TypedValue::Hlc(HLC::from_packed(value as u64)))
            .unwrap_or(TypedValue::Null),
        Some(ColumnType::Int) | None => optional!(i64).map(TypedValue::Int).unwrap_or(TypedValue::Null),
    })
}

/// Read cell `idx` of a result row that is not a declared row-store read
/// (the blob, key, audit, count, schema-version and dataset column-statistics
/// count reads) as `T`. A value the
/// driver cannot decode as `T` is `StorageError::CorruptStoredValue` naming
/// the table and column, with the driver's message (`pg_err_text`, SQLSTATE
/// 22/23 text withheld) and never the value; it never panics as `row.get`
/// does (PERSISTENCEKIT_SPEC I-3a).
pub(super) fn read_cell<'a, T: postgres::types::FromSql<'a>>(
    row: &'a postgres::Row,
    idx: usize,
    table: &str,
    column: &str,
) -> StorageResult<T> {
    row.try_get::<_, T>(idx).map_err(|error| StorageError::CorruptStoredValue {
        table: table.to_owned(),
        column: column.to_owned(),
        stored_text: format!("{READ_FAILED_PREFIX}{}", pg_err_text(&error)),
    })
}

/// Read a `COUNT(*)` result through `read_cell`: a BIGINT that is not
/// negative. A value that does not read raises; it never reads as 0.
pub(super) fn read_count(row: &postgres::Row, table: &str) -> StorageResult<usize> {
    let n: i64 = read_cell(row, 0, table, "count")?;
    usize::try_from(n).map_err(|_| StorageError::CorruptStoredValue {
        table: table.to_owned(),
        column: "count".to_owned(),
        stored_text: "postgres read failed: count is negative".to_owned(),
    })
}
