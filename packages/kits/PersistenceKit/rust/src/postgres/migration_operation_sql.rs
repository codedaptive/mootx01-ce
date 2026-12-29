//! `migration_operation_sql`: the statements one declared migration operation issues.

use super::*;

/// Whether `table` declares `name` as a `Text` column, stored or generated.
pub(super) fn is_text_key_column(table: &TableDeclaration, name: &str) -> bool {
    table.columns.iter().any(|c| c.name == name && matches!(c.column_type, ColumnType::Text))
        || table
            .generated_columns
            .iter()
            .any(|g| g.name == name && matches!(g.column_type, ColumnType::Text))
}

pub fn migration_operation_sql(
    op: &crate::schema::SchemaOperation,
    schema: &SchemaDeclaration,
) -> StorageResult<Vec<String>> {
    use crate::schema::SchemaOperation as Op;
    Ok(match op {
        Op::CreateTable(decl) => {
            let mut statements = vec![REJECT_MUTATION_FN.to_string(), create_table_sql(decl)];
            statements.extend(append_only_trigger_statements(decl));
            statements
        }
        Op::DropTable { name } => vec![format!("DROP TABLE IF EXISTS {}", quote_identifier(name))],
        Op::AddColumn { table, column } => vec![format!(
            "ALTER TABLE {} ADD COLUMN IF NOT EXISTS {}",
            quote_identifier(table),
            column_sql(column)
        )],
        Op::DropColumn { table, column_name } => vec![format!(
            "ALTER TABLE {} DROP COLUMN IF EXISTS {}",
            quote_identifier(table),
            quote_identifier(column_name)
        )],
        Op::RenameColumn { table, from, to } => vec![format!(
            "ALTER TABLE {} RENAME COLUMN {} TO {}",
            quote_identifier(table),
            quote_identifier(from),
            quote_identifier(to)
        )],
        Op::AddIndex(decl) => vec![create_index_sql(decl, schema)?],
        Op::DropIndex { name } => vec![format!("DROP INDEX IF EXISTS {}", quote_identifier(name))],
        Op::Custom { postgresql, .. } => postgresql.iter().cloned().collect(),
        Op::RebuildTable { name } => {
            let declared = schema
                .tables
                .iter()
                .find(|t| &t.name == name)
                .ok_or_else(|| StorageError::InvalidQuery {
                    detail: format!("rebuildTable: table {name} is not declared"),
                })?;
            let table = quote_identifier(name);
            declared
                .columns
                .iter()
                .filter(|c| !c.nullable)
                .map(|c| {
                    format!("ALTER TABLE {table} ALTER COLUMN {} SET NOT NULL", quote_identifier(&c.name))
                })
                .collect()
        }
    })
}
