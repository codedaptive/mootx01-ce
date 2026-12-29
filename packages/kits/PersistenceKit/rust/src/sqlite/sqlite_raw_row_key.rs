//! A row's key from its raw SQLite row.

use super::*;

/// Decode delete/update identity from the storage cell. Only a single-column
/// primary key content-derives non-empty text; other keys require UUID text.
/// An INTEGER cell keys by `integer_row_key` only when `integer_pk` (a single
/// key declared `ColumnType::Int`); other cells cannot recover insert's minted
/// identity.
pub(super) fn sqlite_raw_row_key(
    cell: ValueRef<'_>,
    single_pk: bool,
    integer_pk: bool,
) -> rusqlite::Result<Option<RowKey>> {
    let bytes = match cell {
        ValueRef::Text(bytes) => bytes,
        ValueRef::Integer(value) if integer_pk => {
            return Ok(Some(crate::row_key_derivation::integer_row_key(value)));
        }
        _ => return Ok(None),
    };
    let text = str::from_utf8(bytes).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
    })?;
    if single_pk && !text.is_empty() {
        return Ok(Some(crate::row_key_derivation::deterministic_row_key(text)));
    }
    Ok(crate::row_key_derivation::parse_uuid_text(text))
}
