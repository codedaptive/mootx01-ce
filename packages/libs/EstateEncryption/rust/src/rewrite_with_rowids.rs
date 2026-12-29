//! Rewrites one table of the copy with its source rowids.

use crate::{MigrationResult, exec, quoted_for_display, rewritten_rows_match, sql_identifier_quoted, sqlite_error_escaped_detail};
use rusqlite::Connection;

/// Rewrites one table of the copy so every row keeps its source rowid. The copy's
/// rows are deleted and the source's rows are inserted back with the alias in the
/// column list, read from `main` in alias order. The alias is written explicitly,
/// so the engine has no rowid to assign, and the ORDER BY on it makes the insert
/// order the same on every run. Each identifier goes through `sql_identifier_quoted`,
/// because the table and column names come from the file being exported and are
/// data, not SQL.
///
/// The copy's triggers are written by `sqlcipher_export` after the rows, so they
/// exist when this runs. On SQLite 3.53.1 (SQLCipher) they do not fire on this
/// connection: an explicit INSERT into the copied table after the pass fires none
/// of them. `export_rowid_v06_trigger_log_is_copied_exactly` guards that. If a
/// future engine makes them fire here, the DELETE and INSERT below would write log
/// rows, and that test would fail.
///
/// The statement runs through `exec`, so a failure reports SQLite's message under
/// the step name `rowid`. A constraint error from the INSERT is one such failure.
///
/// After the INSERT, `rewritten_rows_match` compares the copy's rows with the
/// source's. A mismatch fails the export with the step name `rowid` and the detail
/// `the rewritten rows of <name> differ from the source`, where `<name>` is the
/// table name as `quoted_for_display` writes it. The detail is built display-safe
/// here, so `sqlite_error_escaped_detail` stores it without a second escape.
pub(crate) fn rewrite_with_rowids(
    conn: &Connection,
    table: &str,
    alias: &str,
    columns: &[String],
) -> MigrationResult<()> {
    let table_sql = sql_identifier_quoted(table);
    let alias_sql = sql_identifier_quoted(alias);
    let mut listed = vec![alias_sql.clone()];
    listed.extend(columns.iter().map(|column| sql_identifier_quoted(column)));
    let list = listed.join(", ");
    let sql = format!(
        "DELETE FROM encrypted.{table_sql}; \
         INSERT INTO encrypted.{table_sql} ({list}) \
         SELECT {list} FROM main.{table_sql} ORDER BY {alias_sql};"
    );
    exec(conn, &sql, "rowid")?;
    if !rewritten_rows_match(conn, table, alias, columns)? {
        return Err(sqlite_error_escaped_detail(
            "rowid",
            format!(
                "the rewritten rows of {} differ from the source",
                quoted_for_display(table)
            ),
        ));
    }
    Ok(())
}
