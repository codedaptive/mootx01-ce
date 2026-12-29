//! The row keys of the rows a predicate matches.

use super::*;

/// Collect row keys before `delete` so its notifications carry each row's key.
/// Use the schema's first primary-key column; without a declared PK, use a
/// non-generated `row_id` column when declared or found on the same connection.
/// With no key column, skip the pre-read; the delete still runs and counts rows.
///
/// A declared single-column PK stored as TEXT uses `deterministic_row_key`
/// (UUID text as its UUID, other non-empty text derived; SPEC D-1), and one
/// declared `ColumnType::Int` stored as INTEGER uses `integer_row_key`, matching
/// insert keying. Otherwise only hyphenated UUID text is a key, independently
/// of insert keying. Other cells (REAL, BLOB, NULL, INTEGER under any other
/// key) and empty text produce no key; the write's affected-row count is unchanged.
pub(super) fn fetch_matching_keys(
    conn: &Connection,
    schema: Option<&SchemaDeclaration>,
    table: &str,
    predicate: &StoragePredicate,
) -> StorageResult<Vec<RowKey>> {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    let pk_columns: &[String] = declaration.map(|t| t.primary_key.as_slice()).unwrap_or(&[]);
    if pk_columns.is_empty() && !sqlite_has_row_id_column(conn, schema, table)? {
        return Ok(Vec::new());
    }
    let single_pk = pk_columns.len() == 1;
    let integer_pk = declaration.is_some_and(crate::row_key_derivation::keys_by_integer);
    let pk_col = pk_columns.first().cloned().unwrap_or_else(|| "row_id".to_string());
    let mut binds: Vec<SqlValue> = Vec::new();
    // Compile and every SQLite read stage must succeed before delete may run;
    // a failed pre-read must not turn a mutation into an unannounced write.
    let where_sql = compile_predicate(predicate, &mut binds)?;
    let sql = format!("SELECT \"{pk_col}\" FROM {} WHERE {where_sql}", quote_identifier(table));
    // prepare_cached: the SELECT text is the same for every delete of one
    // table and predicate shape, so the connection's statement cache parses
    // it once per shape rather than once per delete.
    let mut stmt = conn.prepare_cached(&sql).map_err(|e| map_sql_err(e, table))?;
    let mut rows = stmt.query(params_from_iter(binds)).map_err(|e| map_sql_err(e, table))?;
    let mut keys = Vec::new();
    while let Some(row) = rows.next().map_err(|e| map_sql_err(e, table))? {
        let cell = row.get_ref(0).map_err(|e| map_sql_err(e, table))?;
        if let Some(key) = sqlite_raw_row_key(cell, single_pk, integer_pk).map_err(|e| map_sql_err(e, table))? {
            keys.push(key);
        }
    }
    Ok(keys)
}
