//! `pg_dataset_insert_row`: one dataset row's INSERT.

use super::*;

// ── Dataset INSERT helper (private to `postgres`) ──────────────────────────

/// Insert one row into a dataset table. Column names are sorted (BTreeMap
/// key iteration is in sorted order) for consistent placeholder numbering.
/// Validates each column name via `validate_sql_identifier` before it enters
/// the INSERT column list.
pub(super) fn pg_dataset_insert_row(
    client: &mut Client,
    table: &str,
    row: &BTreeMap<String, TypedValue>,
) -> StorageResult<()> {
    if row.is_empty() {
        return Ok(());
    }
    let keys: Vec<&String> = row.keys().collect();
    for k in &keys {
        validate_sql_identifier(k)?;
    }
    let cols = keys.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(", ");
    let ph = (1..=keys.len()).map(|i| format!("${i}")).collect::<Vec<_>>().join(", ");
    let sql = format!("INSERT INTO {} ({cols}) VALUES ({ph})", quote_identifier(table));
    let params: Vec<PgParam> = keys.iter().map(|k| to_param(&row[*k])).collect();
    client.execute(&sql, &param_refs(&params)).map_err(|e| StorageError::BackendError {
        underlying: format!("pg_dataset_insert_row: {}", pg_err_text(&e)),
    })?;
    Ok(())
}
