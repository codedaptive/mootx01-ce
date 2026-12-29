//! A row's key from its values, by the declared primary key.

use super::*;

/// Derive the outbound `RowKey` from the written values: use the first
/// declared PK column, or `row_id` when the table declares no key.
///
/// UUID values and exactly 36-byte hyphenated UUID text identify the row
/// directly, in either letter case. A single-column TEXT primary key
/// content-derives other text via `deterministic_row_key`, an integer in a
/// single-column key declared `ColumnType::Int` derives `integer_row_key`, and
/// a primary key of two or more columns derives `composite_row_key` from all
/// its columns, keeping one identity across spokes. Any other single-column
/// value, and an absent or undecodable `row_id`, mints a fresh key rather than
/// content-deriving one. Inserts and keyed upserts use this result for
/// their change and handle. A keyless upsert hit without a decodable written
/// row_id instead uses the pre-write stored row_id; with none, only its handle
/// mints a key and no change is recorded (S-76).
pub(super) fn extract_row_key(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> RowKey {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    let pk_columns: &[String] = declaration.map(|t| t.primary_key.as_slice()).unwrap_or(&[]);
    let pk_col = pk_columns.first().map(String::as_str).unwrap_or("row_id");
    match values.get(pk_col) {
        Some(TypedValue::Uuid(key)) => return *key,
        Some(TypedValue::Text(text)) => {
            if let Some(key) = crate::row_key_derivation::parse_uuid_text(text) {
                return key;
            }
            if pk_columns.len() == 1 {
                return crate::row_key_derivation::deterministic_row_key(text);
            }
        }
        Some(TypedValue::Int(value)) if declaration.is_some_and(crate::row_key_derivation::keys_by_integer) => {
            return crate::row_key_derivation::integer_row_key(*value);
        }
        _ => {}
    }
    if pk_columns.len() >= 2 {
        return crate::row_key_derivation::composite_row_key(pk_columns, values);
    }
    Uuid::new_v4()
}
