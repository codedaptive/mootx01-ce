//! Every user table of a database with its row count.

use crate::{MigrationResult, count_rows, open_raw, sqlite_error};
use std::path::Path;

/// Every user table (name → TOTAL row count), enumerated from `sqlite_master`.
/// Enumerated, not listed: a gate built on a fixed table list goes silently
/// incomplete the day the schema grows a table, and an unfaithful copy could
/// then pass by preserving only the listed four.
pub fn all_table_counts(
    path: &Path,
    key: Option<&[u8]>,
) -> MigrationResult<std::collections::BTreeMap<String, i64>> {
    let conn = open_raw(path, key)?;
    let mut stmt = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' \
             AND name NOT LIKE 'sqlite_%' ORDER BY name;",
        )
        .map_err(|e| sqlite_error("list tables", e.to_string()))?;
    let names: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))
        .and_then(|rows| rows.collect())
        .map_err(|e| sqlite_error("list tables", e.to_string()))?;
    let mut counts = std::collections::BTreeMap::new();
    for table in names {
        let n = count_rows(&conn, &table)?;
        counts.insert(table, n);
    }
    Ok(counts)
}
