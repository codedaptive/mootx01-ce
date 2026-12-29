//! Apply one migration operation.

use super::*;

pub fn apply_migration_operation(
    conn: &rusqlite::Connection,
    schema: &SchemaDeclaration,
    op: &crate::schema::SchemaOperation,
) -> StorageResult<()> {
    use crate::schema::SchemaOperation as Op;
    let exec = |sql: &str| {
        conn.execute_batch(sql)
            .map_err(|e| StorageError::BackendError {
                underlying: format!("migration ddl: {e}"),
            })
    };
    match op {
        Op::CreateTable(decl) => {
            exec(&create_table_sql(decl))?;
            for trigger in append_only_triggers(decl) {
                exec(&trigger)?;
            }
        }
        Op::DropTable { name } => {
            exec(&format!("DROP TABLE IF EXISTS {}", quote_identifier(name)))?
        }
        Op::AddColumn { table, column } => {
            // Idempotent: skip when present (fresh DBs create the latest
            // layout before replaying migrations).
            if !column_exists(conn, table, &column.name) {
                let mut sql = format!(
                    "ALTER TABLE {} ADD COLUMN {} {}",
                    quote_identifier(table),
                    quote_identifier(&column.name),
                    native_type(column.column_type)
                );
                if !column.nullable {
                    sql.push_str(" NOT NULL DEFAULT ");
                    sql.push_str(&default_literal_sql(
                        column.default_value.as_ref().unwrap_or(&TypedValue::Null),
                    ));
                }
                exec(&sql)?;
            }
        }
        Op::DropColumn { table, column_name } => {
            // Idempotent, the AddColumn rule in reverse: a migration capsule
            // replays a kit's ladder on estates that may already carry the
            // drop (a fresh estate creates the latest layout, a re-run of the
            // capsule finds the column gone). SQLite has no DROP COLUMN IF
            // EXISTS, so probe the table's columns and skip when absent.
            if column_exists(conn, table, column_name) {
                exec(&format!(
                    "ALTER TABLE {} DROP COLUMN {}",
                    quote_identifier(table),
                    quote_identifier(column_name)
                ))?;
            }
        }
        Op::RenameColumn { table, from, to } => {
            exec(&format!(
                "ALTER TABLE {} RENAME COLUMN {} TO {}",
                quote_identifier(table),
                quote_identifier(from),
                quote_identifier(to)
            ))?
        }
        Op::AddIndex(decl) => exec(&create_index_sql(decl)?)?,
        Op::DropIndex { name } => exec(&format!("DROP INDEX IF EXISTS {}", quote_identifier(name)))?,
        Op::Custom { sqlite, .. } => {
            if let Some(sql) = sqlite {
                exec(sql)?;
            }
        }
        Op::RebuildTable { name } => rebuild_table(conn, schema, name)?,
    }
    Ok(())
}
