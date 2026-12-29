//! `pg_returned_update_changes` and its helpers: update notifications from RETURNING.

use super::*;

/// Select declared ordinary/generated columns and the notification key once.
/// Undeclared tables have no declared values, so only their physical key is read.
pub(super) fn pg_update_returning_list(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    key_column: &str,
) -> String {
    let Some(declaration) = schema.and_then(|schema| schema.tables.iter().find(|decl| decl.name == table)) else {
        return quote_identifier(key_column);
    };
    let columns: Vec<&str> = declaration.columns.iter().map(|column| column.name.as_str())
        .chain(declaration.generated_columns.iter().map(|column| column.name.as_str()))
        .collect();
    let select_list = declared_select_list(schema, table);
    if columns.contains(&key_column) {
        return select_list;
    }
    if select_list.is_empty() {
        return quote_identifier(key_column);
    }
    format!("{select_list}, {}", quote_identifier(key_column))
}

/// Update values stay in stored form. A strict value refusal withholds the row
/// rather than failing a statement that already applied; keying is independent.
pub(super) fn pg_returned_update_changes(
    rows: &[postgres::Row],
    primary_key: &[String],
    integer_key: bool,
    schema: Option<&SchemaDeclaration>,
    table: &str,
    key_column: &str,
) -> StorageResult<Vec<TableChange>> {
    let mut changes = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(key_index) = row.columns().iter().position(|column| column.name() == key_column) else { continue };
        let Some(key_value) = pg_returned_key_value(row, key_index, table, integer_key)? else { continue };
        let Some(key) = pg_returned_row_key(&key_value, primary_key, integer_key) else { continue };
        // A declared key column decodes like every declared column; only a key
        // the declaration lacks (a probed physical row_id) uses its server type.
        let key_declared = table_column_type(schema, table, key_column).is_some();
        let values = row.columns().iter().enumerate().map(|(index, column)| {
            let value = if index == key_index && !key_declared {
                Ok(key_value.clone())
            } else {
                read_value(row, index, table_column_type(schema, table, column.name()), table, column.name())
            };
            value.map(|value| (column.name().to_string(), value))
        }).collect::<StorageResult<BTreeMap<String, TypedValue>>>().ok();
        changes.push(TableChange {
            table: table.to_string(),
            event: StorageEvent::Update,
            row_key: Some(key),
            values,
            hlc: None,
            origin: ChangeOrigin::Local,
            changed_columns: None,
        });
    }
    Ok(changes)
}

/// Key decoding follows the server type even when a declaration uses another
/// type, matching delete's notification rule and supporting physical row_id.
/// Integer cells decode only when `integer_key` (a single key declared
/// `ColumnType::Int`), so a Bool, Bitmap or keyless integer still announces nothing.
pub(super) fn pg_returned_key_value(
    row: &postgres::Row,
    index: usize,
    table: &str,
    integer_key: bool,
) -> StorageResult<Option<TypedValue>> {
    use postgres::types::Type;
    let column = &row.columns()[index];
    let kit = match *column.type_() {
        Type::UUID => ColumnType::Uuid,
        Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME | Type::UNKNOWN => ColumnType::Text,
        Type::INT8 if integer_key => ColumnType::Int,
        // `read_value` reads Int as INT8 only; a narrower key column widens here.
        Type::INT4 if integer_key => {
            return read_cell::<Option<i32>>(row, index, table, column.name())
                .map(|value| value.map(|value| TypedValue::Int(value.into())));
        }
        Type::INT2 if integer_key => {
            return read_cell::<Option<i16>>(row, index, table, column.name())
                .map(|value| value.map(|value| TypedValue::Int(value.into())));
        }
        _ => return Ok(None),
    };
    read_value(row, index, Some(kit), table, column.name()).map(Some)
}

pub(super) fn table_column_type(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    column: &str,
) -> Option<ColumnType> {
    schema?.tables.iter().find(|t| t.name == table)?.declared_column_type(column)
}
