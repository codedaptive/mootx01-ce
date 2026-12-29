//! `pg_returned_row_key`, `pg_key_column` and `pg_returned_changes`: notification keys from RETURNING.

use super::*;

/// Derive an update/delete notification key from a returned key cell.
/// Uuid values identify a change directly. Non-empty single-PK text is
/// content-derived; composite/no-PK text must be hyphenated UUID text. An
/// integer keys by `integer_row_key` only when `integer_key` (a single key
/// declared `ColumnType::Int`).
pub(super) fn pg_returned_row_key(value: &TypedValue, primary_key: &[String], integer_key: bool) -> Option<RowKey> {
    match value {
        TypedValue::Uuid(key) => Some(*key),
        TypedValue::Int(value) if integer_key => Some(crate::row_key_derivation::integer_row_key(*value)),
        TypedValue::Text(text) if primary_key.len() == 1 && !text.is_empty() => {
            Some(crate::row_key_derivation::deterministic_row_key(text))
        }
        TypedValue::Text(text) => crate::row_key_derivation::parse_uuid_text(text),
        _ => None,
    }
}

/// Resolve the first declared PK column and its decoding shape (SPEC B-11):
/// the declared primary key, and whether it keys integers (`keys_by_integer`).
/// Without a declared PK, use an ordinary declared `row_id` column, or probe for
/// a physical non-generated `row_id` on the statement's own connection. The
/// uncached probe follows that connection's search_path and sees intervening DDL;
/// an absent relation or column yields no key. Probe errors are statement errors.
pub(super) fn pg_key_column(
    conn: &mut postgres::Client,
    schema: Option<&SchemaDeclaration>,
    table: &str,
) -> Result<Option<(String, Vec<String>, bool)>, postgres::Error> {
    if let Some(declaration) = schema.and_then(|s| s.tables.iter().find(|t| t.name == table)) {
        if let Some(key_column) = declaration.primary_key.first() {
            let integer_key = crate::row_key_derivation::keys_by_integer(declaration);
            return Ok(Some((key_column.clone(), declaration.primary_key.clone(), integer_key)));
        }
        // Generated columns are separate from the declaration's ordinary columns.
        if declaration.columns.iter().any(|column| column.name == "row_id") {
            return Ok(Some(("row_id".to_string(), Vec::new(), false)));
        }
    }
    // Binding a quoted identifier as TEXT makes to_regclass resolve exactly the
    // relation the write names, including mixed case, without interpolating SQL.
    let relation = quote_identifier(table);
    let has_row_id: bool = conn
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_attribute WHERE attrelid = to_regclass($1) AND attname = 'row_id' AND attnum > 0 AND NOT attisdropped AND attgenerated = '')",
            &[&relation],
        )?
        .try_get(0)?;
    Ok(has_row_id.then(|| ("row_id".to_string(), Vec::new(), false)))
}

/// Decode UUID and TEXT, VARCHAR, BPCHAR, NAME or UNKNOWN RETURNING cells, and
/// INT2, INT4 or INT8 cells when `integer_key`, into changes. Other server types
/// emit no change, but callers count every returned row.
pub(super) fn pg_returned_changes(
    rows: &[postgres::Row],
    primary_key: &[String],
    integer_key: bool,
    table: &str,
    event: StorageEvent,
) -> StorageResult<Vec<TableChange>> {
    let mut changes = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(value) = pg_returned_key_value(row, 0, table, integer_key)? else { continue };
        if let Some(key) = pg_returned_row_key(&value, primary_key, integer_key) {
            changes.push(TableChange {
                table: table.to_string(),
                event,
                row_key: Some(key),
                values: None,
                hlc: None,
                origin: ChangeOrigin::Local,
                changed_columns: None,
            });
        }
    }
    Ok(changes)
}
