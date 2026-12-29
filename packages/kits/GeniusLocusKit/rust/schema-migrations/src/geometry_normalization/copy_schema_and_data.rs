// Copies every schema object and row from the attached source into the destination.
// Held whole past 150 lines: the copy is one transaction in one function; cutting it would change its logic.

use rusqlite::Connection;

use super::GeometryNormalizationError;

/// SQL double-quote-escape an identifier (table or column name).
fn sql_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// Copy all schema objects and data from the 'source' attached database
/// into the 'main' (destination) database.
///
/// Uses PRAGMA foreign_keys = OFF during the copy to avoid constraint ordering
/// issues; re-enables it after COMMIT. Uses explicit DDL ordering: tables
/// first (so indexes and triggers have a table to reference), then indexes,
/// views, and triggers.
///
/// # ALTER TABLE column handling
///
/// SQLite rewrites the stored `sqlite_schema.sql` text on `ALTER TABLE ADD COLUMN`,
/// so the stored table DDL includes added columns. After replaying that DDL,
/// `PRAGMA table_info` reconciliation defensively adds any source columns missing
/// from the destination; it adds nothing on a schema SQLite wrote. The INSERT
/// uses an explicit source column list to keep the copy independent of column order.
pub(super) fn copy_schema_and_data(dest: &Connection) -> Result<(), GeometryNormalizationError> {
    // Disable foreign key enforcement during bulk copy — rows are inserted
    // before their referents are necessarily present.
    dest.execute_batch("PRAGMA foreign_keys = OFF;")?;
    dest.execute_batch("BEGIN;")?;

    // 1. Collect user table names and DDL in rowid order (dependency order).
    // name and sql fetched together so table ordering is consistent.
    let tables: Vec<(String, String)> = {
        let mut stmt = dest.prepare(
            "SELECT name, sql FROM source.sqlite_schema \
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND sql IS NOT NULL \
             ORDER BY rowid",
        )?;
        let v: Vec<(String, String)> = stmt
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
            .filter_map(|r| r.ok())
            .collect();
        v
    };

    // 2. For each table: replay DDL, reconcile columns defensively, copy rows.
    for (table, ddl) in &tables {
        let q_name = sql_ident(table);
        let table_escaped = table.replace('"', "\"\"");
        let replay_error = |error| GeometryNormalizationError::SchemaReplay {
            kind: "table".to_owned(),
            name: table.clone(),
            error,
        };

        // Create the table from the sqlite_schema DDL (preserves all original
        // constraints: NOT NULL, CHECK, UNIQUE, REFERENCES).
        dest.execute_batch(ddl).map_err(replay_error)?;

        // Discover source columns in cid order for reconciliation and copying.
        // SQLite's stored DDL includes ALTER-added columns; table_info provides
        // the live column set for the defensive comparison below.
        // PRAGMA columns: cid(0) name(1) type(2) notnull(3) dflt_value(4) pk(5)
        let source_cols: Vec<(String, String, Option<String>)> = {
            let mut stmt = dest.prepare(&format!(
                "PRAGMA source.table_info(\"{table_escaped}\")"
            ))?;
            let v: Vec<(String, String, Option<String>)> = stmt
                .query_map([], |r| Ok((
                    r.get::<_, String>(1)?,          // name
                    r.get::<_, String>(2)?,          // type
                    r.get::<_, Option<String>>(4)?,  // dflt_value
                )))?
                .filter_map(|r| r.ok())
                .collect();
            v
        };

        // Discover which columns the DDL-created destination table has.
        let dest_col_names: std::collections::HashSet<String> = {
            let mut stmt = dest.prepare(&format!(
                "PRAGMA table_info(\"{table_escaped}\")"
            ))?;
            let v: std::collections::HashSet<String> = stmt
                .query_map([], |r| r.get::<_, String>(1))?
                .filter_map(|r| r.ok())
                .collect();
            v
        };

        // Defensively add source columns missing from the replayed destination.
        // This adds nothing on a schema SQLite wrote, since its stored DDL
        // already includes added columns.
        for (col_name, col_type, dflt) in &source_cols {
            if dest_col_names.contains(col_name) {
                continue;
            }
            let col_escaped = col_name.replace('"', "\"\"");
            let q_col = format!("\"{}\"", col_escaped);
            let dflt_clause = match dflt {
                Some(d) => format!(" DEFAULT {d}"),
                None => String::new(),
            };
            dest.execute_batch(&format!(
                "ALTER TABLE main.{q_name} ADD COLUMN {q_col} {col_type}{dflt_clause};"
            )).map_err(replay_error)?;
        }

        // Copy named columns to keep the copy independent of column order.
        let col_list = source_cols
            .iter()
            .map(|(n, _, _)| {
                let e = n.replace('"', "\"\"");
                format!("\"{}\"", e)
            })
            .collect::<Vec<_>>()
            .join(", ");
        if !col_list.is_empty() {
            dest.execute_batch(&format!(
                "INSERT INTO main.{q_name} ({col_list}) \
                 SELECT {col_list} FROM source.{q_name};"
            )).map_err(replay_error)?;
        }
    }

    // 3. Handle sqlite_sequence (implicit AUTOINCREMENT tracker), excluded
    //    from the user-table copy above; check the source schema before copying.
    let has_seq: bool = dest
        .query_row(
            "SELECT COUNT(*) FROM source.sqlite_schema \
             WHERE name = 'sqlite_sequence' AND type = 'table'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|c| c > 0)
        .unwrap_or(false);
    if has_seq {
        // sqlite_sequence is auto-created when the first AUTOINCREMENT table
        // has data written; it already exists in dest after the row copies above.
        dest.execute_batch(
            "INSERT OR REPLACE INTO main.sqlite_sequence \
             SELECT * FROM source.sqlite_sequence;",
        )?;
    }

    // 4–6. Replay indexes, views, then triggers, after all tables and rows.
    // Index data is rebuilt automatically by SQLite.
    for kind in ["index", "view", "trigger"] {
        let objects: Vec<(String, String)> = {
            let mut stmt = dest.prepare(
                "SELECT name, sql FROM source.sqlite_schema \
                 WHERE type = ?1 AND sql IS NOT NULL \
                 ORDER BY rowid",
            )?;
            let objects = stmt
                .query_map([kind], |row| Ok((row.get(0)?, row.get(1)?)))?
                .filter_map(|r| r.ok())
                .collect();
            objects
        };
        for (name, ddl) in objects {
            dest.execute_batch(&ddl).map_err(|error| {
                GeometryNormalizationError::SchemaReplay {
                    kind: kind.to_owned(),
                    name,
                    error,
                }
            })?;
        }
    }

    dest.execute_batch("COMMIT;")?;
    dest.execute_batch("PRAGMA foreign_keys = ON;")?;
    // Checkpoint the destination WAL so all written pages are in the main file
    // (ensures read_reserve_bytes reads from a fully flushed header).
    dest.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;

    Ok(())
}
