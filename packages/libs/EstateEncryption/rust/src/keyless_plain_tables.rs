//! The tables the ROWID PASS rewrites.

use crate::{MigrationResult, count_for_table, query_names};
use rusqlite::Connection;

/// The tables the ROWID PASS rewrites, in name order (BINARY). A table qualifies
/// when all four of these hold.
///
/// - It is an ordinary table of `main` (`type = 'table'` and `wr = 0`). Views,
///   virtual tables and FTS or rtree shadow tables are not rewritten, and a
///   WITHOUT ROWID table has no rowid to keep.
/// - Its name does not begin with `sqlite_`, ASCII case-insensitively. The
///   engine's own bookkeeping tables (`sqlite_sequence`, `sqlite_stat1`,
///   `sqlite_stat4`) are copied by the engine and are never rewritten.
/// - It has no index, explicit or autoindex. A table with an index keeps its
///   rowids through the engine's copy, so it needs no rewrite.
/// - No column has `pk > 0`. An INTEGER PRIMARY KEY column is the rowid itself,
///   and the engine copies it as a value.
pub(crate) fn keyless_plain_tables(conn: &Connection) -> MigrationResult<Vec<String>> {
    let tables = query_names(
        conn,
        "SELECT name FROM pragma_table_list WHERE schema = 'main' AND type = 'table' AND wr = 0 ORDER BY name COLLATE BINARY;",
        [],
    )?;
    let mut selected = Vec::new();
    for table in tables {
        if table
            .as_bytes()
            .get(..7)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"sqlite_"))
        {
            continue;
        }
        let indexes = count_for_table(
            conn,
            "SELECT COUNT(*) FROM pragma_index_list(?1, 'main');",
            &table,
        )?;
        let key_columns = count_for_table(
            conn,
            "SELECT COUNT(*) FROM pragma_table_info(?1, 'main') WHERE pk > 0;",
            &table,
        )?;
        if indexes == 0 && key_columns == 0 {
            selected.push(table);
        }
    }
    Ok(selected)
}
