//! A dataset table's primary-key column.

use super::*;

/// Recover the primary-key column name for a dataset table via PRAGMA table_info.
/// Returns `None` when the table uses SQLite's synthetic rowid key.
pub(super) fn dataset_pk_column_for_table(
    conn: &Connection,
    table_name: &str,
) -> StorageResult<Option<String>> {
    let mut stmt = conn
        .prepare_cached(&format!("PRAGMA table_info({})", quote_identifier(table_name)))
        .map_err(|e| StorageError::BackendError {
            underlying: format!("PRAGMA table_info: {e}"),
        })?;
    let result = stmt
        .query_map([], |row| {
            let pk: i32 = row.get(5)?;
            let name: String = row.get(1)?;
            Ok((pk, name))
        })
        .map_err(|e| StorageError::BackendError {
            underlying: format!("PRAGMA table_info query: {e}"),
        })?
        .find_map(|r| {
            r.ok().and_then(|(pk, name)| {
                if pk > 0 { Some(name) } else { None }
            })
        });
    Ok(result)
}
