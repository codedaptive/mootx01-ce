//! The update of a table no subscription receives updates of.

use super::*;

/// Run `sql` (an `UPDATE ... WHERE ...`) without the pre-read, returning the
/// affected-row count and the keys of the rows it wrote (SPEC B-11, "An update
/// nobody observes"). The key column follows `fetch_matching_rows_with_values`:
/// the declared primary key's first column, else `row_id` when the table has
/// one; a table with neither runs a plain UPDATE and keeps no key. A returned
/// key cell that names no key is counted but keeps no key: the write has
/// applied, and the full path records no change for such a row either.
pub(super) fn sqlite_update_unobserved(
    conn: &Connection,
    schema: Option<&SchemaDeclaration>,
    table: &str,
    sql: &str,
    binds: Vec<SqlValue>,
) -> StorageResult<(usize, Vec<RowKey>)> {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    let pk_columns: &[String] = declaration.map(|t| t.primary_key.as_slice()).unwrap_or(&[]);
    let key_column = match pk_columns.first() {
        Some(column) => column.as_str(),
        None if sqlite_has_row_id_column(conn, schema, table)? => "row_id",
        None => {
            let count = conn.prepare_cached(sql)
                .map_err(|e| map_sql_err(e, table))?
                .execute(params_from_iter(binds))
                .map_err(|e| map_sql_err(e, table))?;
            return Ok((count, Vec::new()));
        }
    };
    let integer_pk = declaration.is_some_and(crate::row_key_derivation::keys_by_integer);
    let mut stmt = conn.prepare_cached(&format!("{sql} RETURNING \"{key_column}\""))
        .map_err(|e| map_sql_err(e, table))?;
    let mut rows = stmt.query(params_from_iter(binds)).map_err(|e| map_sql_err(e, table))?;
    let mut count = 0;
    let mut keys = Vec::new();
    while let Some(row) = rows.next().map_err(|e| map_sql_err(e, table))? {
        count += 1;
        let cell = row.get_ref(0).map_err(|e| map_sql_err(e, table))?;
        if let Ok(Some(key)) = sqlite_raw_row_key(cell, pk_columns.len() == 1, integer_pk) {
            keys.push(key);
        }
    }
    Ok((count, keys))
}
