//! Runs a query whose first column is a name.

use crate::{MigrationResult, rowid_step_error};
use rusqlite::Connection;

/// Runs a query whose first column is a name and returns the names in row order.
/// A table name is bound as a parameter (`?1`), never spliced into the SQL text.
pub(crate) fn query_names<P: rusqlite::Params>(
    conn: &Connection,
    sql: &str,
    params: P,
) -> MigrationResult<Vec<String>> {
    let mut stmt = conn.prepare(sql).map_err(rowid_step_error)?;
    let rows = stmt
        .query_map(params, |row| row.get::<_, String>(0))
        .map_err(rowid_step_error)?;
    let names: rusqlite::Result<Vec<String>> = rows.collect();
    names.map_err(rowid_step_error)
}
