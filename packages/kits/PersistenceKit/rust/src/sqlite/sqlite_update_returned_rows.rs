//! The rows an `UPDATE ... RETURNING` gave back.

use super::*;

/// Exhaust RETURNING before recording anything: step failures are write errors.
/// Cell decode refusals only withhold values, because the write already applied.
pub(super) fn sqlite_update_returned_rows(
    conn: &Connection,
    schema: Option<&SchemaDeclaration>,
    table: &str,
    sql: &str,
    binds: Vec<SqlValue>,
    key_column: &str,
    excluded: &std::collections::HashSet<String>,
) -> StorageResult<Vec<SqliteReturnedUpdateRow>> {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    let single_pk = declaration.is_some_and(|t| t.primary_key.len() == 1);
    let integer_pk = declaration.is_some_and(crate::row_key_derivation::keys_by_integer);
    let mut stmt = conn.prepare_cached(sql).map_err(|error| map_sql_err(error, table))?;
    let mut rows = stmt.query(params_from_iter(binds)).map_err(|error| map_sql_err(error, table))?;
    let mut returned = Vec::new();
    while let Some(row) = rows.next().map_err(|error| map_sql_err(error, table))? {
        // Stepping can reprepare the statement after DDL; use the row's names.
        let mut cells = BTreeMap::new();
        let mut key = None;
        for (index, name) in row.as_ref().column_names().enumerate() {
            let cell = row.get_ref(index).map_err(|error| map_sql_err(error, table))?;
            if name.eq_ignore_ascii_case(key_column) {
                key = sqlite_raw_row_key(cell, single_pk, integer_pk).map_err(|error| map_sql_err(error, table))?;
            }
            cells.insert(name.to_string(), read_value(cell, table_column_type(schema, table, name), table, name).ok());
        }
        let projection = cells.iter()
            .filter(|(name, _)| !excluded.contains(&name.to_ascii_lowercase()))
            .map(|(name, value)| value.clone().map(|value| (name.clone(), value)))
            .collect();
        let values = cells.into_iter()
            .map(|(name, value)| value.map(|value| (name, value)))
            .collect();
        returned.push(SqliteReturnedUpdateRow { key, projection, values });
    }
    Ok(returned)
}
