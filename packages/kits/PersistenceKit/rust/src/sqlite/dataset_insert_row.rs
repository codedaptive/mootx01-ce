//! Insert one dataset row.

use super::*;

/// Insert one row into a dataset table using the existing `to_sql` codec.
pub(super) fn dataset_insert_row(
    conn: &Connection,
    table_name: &str,
    row: &std::collections::BTreeMap<String, TypedValue>,
) -> StorageResult<()> {
    if row.is_empty() {
        return Ok(());
    }
    // BTreeMap keys are sorted — consistent column order for statement cache reuse.
    let keys: Vec<&str> = row.keys().map(|s| s.as_str()).collect();
    for k in &keys {
        validate_sql_identifier(k)?;
    }
    let cols = keys.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ");
    let ph = vec!["?"; keys.len()].join(", ");
    let sql = format!("INSERT INTO {} ({cols}) VALUES ({ph})", quote_identifier(table_name));

    let binds: Vec<SqlValue> = keys
        .iter()
        .map(|k| to_sql(row.get(*k).unwrap_or(&TypedValue::Null)))
        .collect();

    conn.execute(&sql, params_from_iter(binds.iter()))
        .map_err(|e| map_sql_err(e, table_name))?;
    Ok(())
}
