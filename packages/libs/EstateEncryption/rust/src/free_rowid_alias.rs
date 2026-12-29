//! The rowid alias a table's rewrite names the rowid by.

use crate::{MigrationResult, query_names};
use rusqlite::Connection;

/// The rowid alias the rewrite names the rowid by: the first of `rowid`, `_rowid_`
/// and `oid` that no column of the table is called, compared ASCII
/// case-insensitively, with hidden columns counted. A column can shadow an alias
/// (`CREATE TABLE r(rowid, v)`), and the next alias still reaches the real rowid.
/// `None` means all three are column names, so no alias reaches the rowid; the
/// table is then left as the engine copied it. `examples/digest/rowid_alias.rs` applies the
/// same rule, so the digest and the rewrite read a table's rowid the same way.
pub(crate) fn free_rowid_alias(conn: &Connection, table: &str) -> MigrationResult<Option<&'static str>> {
    let names = query_names(
        conn,
        "SELECT name FROM pragma_table_xinfo(?1, 'main');",
        [table],
    )?;
    for alias in ["rowid", "_rowid_", "oid"] {
        if !names.iter().any(|name| name.eq_ignore_ascii_case(alias)) {
            return Ok(Some(alias));
        }
    }
    Ok(None)
}
