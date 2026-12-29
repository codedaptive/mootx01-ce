/// The name that selects the real rowid of rowid table `table`: the first of
/// `rowid`, `_rowid_` and `oid` that no column of the table is named. Column names
/// are compared ASCII case-insensitively, and hidden columns count.
///
/// The choice is made per table because a column can shadow an alias:
/// `CREATE TABLE r(rowid, v)` leaves the real rowid reachable only as `_rowid_`.
/// When all three are column names no alias reaches the real rowid, and the
/// digest fails rather than skipping the rowid.
pub(crate) fn rowid_alias(conn: &rusqlite::Connection, table: &str) -> rusqlite::Result<&'static str> {
    // 'main' pins the schema, as in `primary_key_order`.
    let mut columns = conn.prepare("SELECT name FROM pragma_table_xinfo(?1, 'main');")?;
    let names: Vec<String> = columns
        .query_map([table], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<_>>()?;
    for alias in ["rowid", "_rowid_", "oid"] {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(alias)) {
            return Ok(alias);
        }
    }
    Err(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
        Some(format!(
            "table {}: rowid, _rowid_ and oid are all column names, so no alias selects the rowid",
            estate_encryption::escaped_for_display(table)
        )),
    ))
}
