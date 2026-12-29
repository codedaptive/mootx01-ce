//! The row an upsert's conflict columns name.

use super::*;

/// Fetch the full column values for the first row matching `conflict_columns`
/// from `values`. Returns `None` if no matching row exists or on error.
///
/// Used by `upsert` to compute `changed_columns` before the INSERT ON CONFLICT.
/// Cost: one O(1) SELECT on the conflict-column index. The Mutex serializes
/// writes so there is no interleaving between this read and the upsert.
pub(super) fn fetch_row_by_conflict_columns(
    conn: &Connection,
    schema: Option<&SchemaDeclaration>,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
    conflict_columns: &[String],
) -> StorageResult<Option<BTreeMap<String, TypedValue>>> {
    if conflict_columns.is_empty() {
        return Ok(None);
    }
    let pairs: Vec<(&String, &TypedValue)> = conflict_columns
        .iter()
        .filter_map(|col| values.get(col).map(|v| (col, v)))
        .collect();
    if pairs.is_empty() {
        return Ok(None);
    }
    let where_sql = pairs
        .iter()
        .map(|(col, _)| format!("\"{col}\" = ?"))
        .collect::<Vec<_>>()
        .join(" AND ");
    let sql = format!("SELECT * FROM {} WHERE {where_sql} LIMIT 1", quote_identifier(table));
    let binds: Vec<SqlValue> = pairs.iter().map(|(_, v)| to_sql(v)).collect();
    let mut stmt = conn.prepare_cached(&sql).map_err(|e| map_sql_err(e, table))?;
    let mut rows = stmt.query(params_from_iter(binds)).map_err(|e| map_sql_err(e, table))?;
    let Some(row) = rows.next().map_err(|e| map_sql_err(e, table))? else {
        return Ok(None);
    };
    // SQLite can reprepare a cached SELECT on its first step after DDL.
    let col_names: Vec<String> = row.as_ref().column_names().map(|s| s.to_string()).collect();
    let mut result: BTreeMap<String, TypedValue> = BTreeMap::new();
    for (i, name) in col_names.iter().enumerate() {
        let vref = row.get_ref(i).map_err(|e| map_sql_err(e, table))?;
        let kit = table_column_type(schema, table, name);
        result.insert(name.clone(), read_value(vref, kit, table, name)?);
    }
    Ok(Some(result))
}
