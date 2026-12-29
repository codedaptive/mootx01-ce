//! Every non-table schema object of a database by name.

use crate::{MigrationResult, open_raw, sqlite_error};
use std::path::Path;

/// Every non-table schema object (index, trigger, view) by name.
///
/// Row counts cannot see these. An index dropped by a conversion preserves
/// every row, passes an integrity check, and passes a table-by-table count
/// comparison — and changes retrieval, because the planner no longer has the
/// index. `sqlcipher_export()` copies indexes and triggers, so this comparison
/// is expected to hold; it is here because the failure it catches is silent in
/// every other check.
pub fn schema_objects(path: &Path, key: Option<&[u8]>) -> MigrationResult<Vec<String>> {
    let conn = open_raw(path, key)?;
    let mut stmt = conn
        .prepare(
            "SELECT type || ':' || name FROM sqlite_master \
             WHERE type IN ('index','trigger','view') AND name NOT LIKE 'sqlite_%' \
             ORDER BY type, name;",
        )
        .map_err(|e| sqlite_error("list schema objects", e.to_string()))?;
    stmt.query_map([], |r| r.get::<_, String>(0))
        .and_then(|rows| rows.collect())
        .map_err(|e| sqlite_error("list schema objects", e.to_string()))
}
