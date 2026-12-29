//! The columns an update's before/after pairing leaves out.

use super::*;

/// Physical generated columns must not participate in pairing: their values
/// can change with SET even when their names are absent from the SET list.
/// Probe the statement's connection without caching so custom DDL is visible.
pub(super) fn sqlite_update_pairing_exclusions(
    conn: &Connection,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> StorageResult<std::collections::HashSet<String>> {
    let mut excluded: std::collections::HashSet<String> =
        values.keys().map(|name| name.to_ascii_lowercase()).collect();
    let mut stmt = conn.prepare(
        "SELECT name FROM pragma_table_xinfo(?1) WHERE hidden IN (2, 3)",
    ).map_err(|error| map_sql_err(error, table))?;
    let mut rows = stmt.query([table]).map_err(|error| map_sql_err(error, table))?;
    while let Some(row) = rows.next().map_err(|error| map_sql_err(error, table))? {
        let name: String = row.get(0).map_err(|error| map_sql_err(error, table))?;
        excluded.insert(name.to_ascii_lowercase());
    }
    Ok(excluded)
}
