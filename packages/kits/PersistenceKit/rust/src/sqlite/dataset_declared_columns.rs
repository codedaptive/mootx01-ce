//! A dataset table's declared columns.

use super::*;

pub(super) fn dataset_declared_columns(
    conn: &Connection,
    table_name: &str,
) -> StorageResult<Option<std::collections::HashMap<String, String>>> {
    let mut stmt = conn
        .prepare_cached(&format!("PRAGMA table_info({})", quote_identifier(table_name)))
        .map_err(|e| StorageError::BackendError {
            underlying: format!("PRAGMA table_info: {e}"),
        })?;
    let columns: std::collections::HashMap<String, String> = stmt
        .query_map([], |row| Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?)))
        .map_err(|e| StorageError::BackendError {
            underlying: format!("PRAGMA table_info query: {e}"),
        })?
        .collect::<Result<_, _>>()
        .map_err(|e| StorageError::BackendError {
            underlying: format!("PRAGMA table_info query: {e}"),
        })?;
    Ok(if columns.is_empty() { None } else { Some(columns) })
}
