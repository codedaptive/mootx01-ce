//! Rebuild a table to a new declaration.

use super::*;

/// The twelve-step rebuild SQLite documents for a change only CREATE TABLE
/// can express (see `SchemaOperation::RebuildTable`). The declared layout is
/// created under a temporary name, the stored columns both layouts share are
/// copied (PRAGMA table_info lists stored columns only, so generated columns
/// recompute), the old table is dropped, the new one takes its name, and the
/// table's append-only triggers and every index declared for it — in the
/// schema's index list or added by a ladder hop — are recreated, because
/// DROP TABLE took them with the old table. One savepoint makes the whole
/// rebuild atomic.
pub(super) fn rebuild_table(
    conn: &rusqlite::Connection,
    schema: &SchemaDeclaration,
    name: &str,
) -> StorageResult<()> {
    use crate::schema::SchemaOperation as Op;
    let declared = schema
        .tables
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| StorageError::InvalidQuery {
            detail: format!("rebuildTable: table {name} is not declared"),
        })?;
    let exec = |sql: &str| {
        conn.execute_batch(sql).map_err(|e| StorageError::BackendError {
            underlying: format!("rebuild table {name}: {e}"),
        })
    };
    let stored: Vec<String> = conn
        .prepare(&format!("PRAGMA table_info({})", quote_identifier(name)))
        .and_then(|mut stmt| {
            let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .map_err(|e| StorageError::BackendError {
            underlying: format!("rebuild table {name}: probe: {e}"),
        })?;
    let carried: Vec<String> = declared
        .columns
        .iter()
        .map(|c| c.name.clone())
        .filter(|c| stored.contains(c))
        .collect();
    let list = carried
        .iter()
        .map(|c| quote_identifier(c))
        .collect::<Vec<_>>()
        .join(", ");
    let temporary = format!("{name}__rebuild");
    let quoted_name = quote_identifier(name);
    let quoted_temporary = quote_identifier(&temporary);
    let mut temporary_declaration = declared.clone();
    temporary_declaration.name = temporary.clone();
    let ladder_indices = schema
        .migrations
        .iter()
        .flat_map(|m| m.operations.iter())
        .filter_map(|op| match op {
            Op::AddIndex(index) if index.table == name => Some(index),
            _ => None,
        });
    exec("SAVEPOINT rebuild_table")?;
    let outcome = (|| -> StorageResult<()> {
        exec(&format!("DROP TABLE IF EXISTS {quoted_temporary}"))?;
        exec(&create_table_sql(&temporary_declaration))?;
        exec(&format!(
            "INSERT INTO {quoted_temporary} ({list}) SELECT {list} FROM {quoted_name}"
        ))?;
        exec(&format!("DROP TABLE {quoted_name}"))?;
        exec(&format!("ALTER TABLE {quoted_temporary} RENAME TO {quoted_name}"))?;
        for trigger in append_only_triggers(declared) {
            exec(&trigger)?;
        }
        for index in schema.indices.iter().filter(|i| i.table == name).chain(ladder_indices) {
            exec(&create_index_sql(index)?)?;
        }
        Ok(())
    })();
    match outcome {
        Ok(()) => exec("RELEASE rebuild_table"),
        Err(e) => {
            let _ = exec("ROLLBACK TO rebuild_table");
            let _ = exec("RELEASE rebuild_table");
            Err(e)
        }
    }
}
