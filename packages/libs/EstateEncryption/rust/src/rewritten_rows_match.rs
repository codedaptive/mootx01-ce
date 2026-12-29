//! Whether a rewritten table's rows equal the source's.

use crate::{MigrationResult, rowid_step_error, sql_identifier_quoted};
use rusqlite::Connection;

/// Whether the copy's rows of `table` equal the source's, column by column. The rows
/// are matched on the alias, which is unique in each table, and the counts must be
/// equal. Each value is compared with `quote()`, not `=`, because `quote()` keeps
/// the storage class: a TEXT `'007'` and an INTEGER 7 compare equal under `=` but
/// quote differently. Generated columns are left out, as `visible_columns` leaves
/// them out of the INSERT.
///
/// Every identifier goes through `sql_identifier_quoted`, because the names come
/// from the file being exported. The count and the match are one query, so the
/// result is 1 or 0.
pub(crate) fn rewritten_rows_match(
    conn: &Connection,
    table: &str,
    alias: &str,
    columns: &[String],
) -> MigrationResult<bool> {
    let table_sql = sql_identifier_quoted(table);
    let alias_sql = sql_identifier_quoted(alias);
    let mut same_values = String::new();
    for column in columns {
        let column_sql = sql_identifier_quoted(column);
        same_values.push_str(&format!(
            " AND quote(e.{column_sql}) IS quote(m.{column_sql})"
        ));
    }
    let sql = format!(
        "SELECT (SELECT count(*) FROM main.{table_sql}) = (SELECT count(*) FROM encrypted.{table_sql}) \
         AND NOT EXISTS (SELECT 1 FROM main.{table_sql} AS m WHERE NOT EXISTS (\
         SELECT 1 FROM encrypted.{table_sql} AS e WHERE e.{alias_sql} = m.{alias_sql}{same_values}));"
    );
    let matched: i64 = conn
        .query_row(&sql, [], |row| row.get(0))
        .map_err(rowid_step_error)?;
    Ok(matched == 1)
}
