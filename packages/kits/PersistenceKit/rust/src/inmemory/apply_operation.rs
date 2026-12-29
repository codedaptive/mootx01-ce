//! apply_operation: apply one schema operation of a migration hop to the in-memory state.

use super::state::State;
use super::table::Table;
use crate::error::{StorageError, StorageResult};
use crate::schema::SchemaOperation;
use crate::types::TypedValue;

pub(super) fn apply_operation(state: &mut State, op: SchemaOperation, to_version: i32) -> StorageResult<()> {
    match op {
        SchemaOperation::CreateTable(decl) => {
            state.tables.insert(decl.name.clone(), Table::new(decl));
            Ok(())
        }
        SchemaOperation::DropTable { name } => {
            state.tables.remove(&name);
            Ok(())
        }
        SchemaOperation::AddColumn { table, column } => {
            let t = state
                .tables
                .get_mut(&table)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("addColumn: table {} not found", table),
                })?;
            // Idempotent: fresh DBs create the latest layout before replaying
            // migrations, so a column may already be present. Skip without
            // changing its declaration or backfilling any rows in that case.
            if t.declaration.columns.iter().any(|c| c.name == column.name) {
                return Ok(());
            }
            if !column.nullable {
                // Timestamp is excluded so both InMemory ports agree:
                // Rust SQLite renders a Timestamp default as NULL.
                match column.default_value.as_ref() {
                    Some(default @ (TypedValue::Bool(_)
                    | TypedValue::Int(_)
                    | TypedValue::Bitmap(_)
                    | TypedValue::Float(_)
                    | TypedValue::Text(_)
                    | TypedValue::Uuid(_)
                    | TypedValue::Hlc(_))) => {
                        for row in t.rows.values_mut() {
                            row.insert(column.name.clone(), default.clone());
                        }
                        // The backfill writes the stored values of every row, so
                        // an indexed column added here (named by the primary key,
                        // a unique constraint or a registered declared index)
                        // must be reachable through the index.
                        t.reindex();
                    }
                    _ if !t.rows.is_empty() => {
                        return Err(StorageError::MigrationFailed {
                            version: to_version,
                            reason: format!(
                                "addColumn: table {}, column {} is NOT NULL with no default InMemory can backfill",
                                table, column.name
                            ),
                        });
                    }
                    _ => {}
                }
            }
            t.declaration.columns.push(column);
            Ok(())
        }
        SchemaOperation::DropColumn { table, column_name } => {
            let t = state
                .tables
                .get_mut(&table)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("dropColumn: table {} not found", table),
                })?;
            t.declaration.columns.retain(|c| c.name != column_name);
            for row in t.rows.values_mut() {
                row.remove(&column_name);
            }
            // Dropping an indexed column leaves rows without that value: the
            // rebuild leaves nothing findable through it.
            t.reindex();
            Ok(())
        }
        // Registers the index's columns on its table (an absent table is
        // skipped, as at `open`); the hop's restore point carries the
        // registration back out if a later operation of the hop fails.
        SchemaOperation::AddIndex(index) => {
            if let Some(t) = state.tables.get_mut(&index.table) {
                t.register_index(&index.name, &index.columns);
            }
            Ok(())
        }
        // The operation carries only the name: unregister it from whichever
        // table holds it.
        SchemaOperation::DropIndex { name } => {
            for t in state.tables.values_mut() {
                t.unregister_index(&name);
            }
            Ok(())
        }
        SchemaOperation::RenameColumn { .. } | SchemaOperation::Custom { .. } => Ok(()),
        // The in-memory table already carries the current declaration
        // (tables are created at the latest layout on open); nothing to
        // rebuild. See `SchemaOperation::RebuildTable`.
        SchemaOperation::RebuildTable { .. } => Ok(()),
    }
}
