//! The rows a predicate matches, with their values.

use super::*;

/// Fetch full column values and raw-cell-derived keys for every matching row.
/// Retain duplicate and undecodable keys: SET may supply a post-update identity.
/// The key follows delete's cell rule (`sqlite_raw_row_key`), independently of
/// the schema decoder.
/// Runs only for an update some subscription receives; an update nobody
/// observes skips it (B-11). With no key column, skip the pre-read. The
/// connection Mutex covers this read and the UPDATE. Probe, predicate,
/// preparation, query-start, step and decoding errors fail before mutation; no
/// partial vector is returned.
pub(super) fn fetch_matching_rows_with_values(
    conn: &Connection,
    schema: Option<&SchemaDeclaration>,
    table: &str,
    predicate: &StoragePredicate,
) -> StorageResult<Vec<(Option<RowKey>, BTreeMap<String, TypedValue>)>> {
    let declaration = schema.and_then(|s| s.tables.iter().find(|t| t.name == table));
    let pk_columns: &[String] = declaration.map(|t| t.primary_key.as_slice()).unwrap_or(&[]);
    if pk_columns.is_empty() && !sqlite_has_row_id_column(conn, schema, table)? {
        return Ok(Vec::new());
    }
    let integer_pk = declaration.is_some_and(crate::row_key_derivation::keys_by_integer);
    let pk_col = pk_columns.first().cloned().unwrap_or_else(|| "row_id".to_string());
    let mut binds: Vec<SqlValue> = Vec::new();
    let where_sql = compile_predicate(predicate, &mut binds)?;
    let sql = format!("SELECT * FROM {} WHERE {where_sql}", quote_identifier(table));
    let mut stmt = conn.prepare_cached(&sql).map_err(|e| map_sql_err(e, table))?;
    let mut col_names: Option<Vec<String>> = None;
    let mut rows_q = stmt.query(params_from_iter(binds)).map_err(|e| map_sql_err(e, table))?;
    let mut result = Vec::new();
    while let Some(row) = rows_q.next().map_err(|e| map_sql_err(e, table))? {
        let col_names = col_names.get_or_insert_with(|| {
            row.as_ref().column_names().map(|s| s.to_string()).collect()
        });
        let mut row_map: BTreeMap<String, TypedValue> = BTreeMap::new();
        let mut row_key: Option<RowKey> = None;
        for (i, name) in col_names.iter().enumerate() {
            let vref = row.get_ref(i).map_err(|e| map_sql_err(e, table))?;
            if name.eq_ignore_ascii_case(&pk_col) {
                row_key = sqlite_raw_row_key(vref, pk_columns.len() == 1, integer_pk)
                    .map_err(|e| map_sql_err(e, table))?;
            }
            let kit = table_column_type(schema, table, name);
            row_map.insert(name.clone(), read_value(vref, kit, table, name)?);
        }
        result.push((row_key, row_map));
    }
    Ok(result)
}
