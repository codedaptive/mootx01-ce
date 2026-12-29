//! `fold_migration_declarations`: one committed hop folded into read-time table layouts.

use super::{SchemaOperation, TableDeclaration};

/// Fold one committed hop into its read-time table layouts (SPEC I-7, S-89).
/// Registered tables seed the fold from the registry. After the first hop's
/// table creation, callers seed unregistered tables from the final declaration
/// restricted to physically present columns (including generated columns), before
/// its operations. Newly created tables therefore keep their full layouts, while
/// older on-disk tables gain no future-hop columns. Registered tables keep their
/// layouts until a committed operation changes them, as InMemory does.
pub fn fold_migration_declarations(
    tables: &mut Vec<TableDeclaration>,
    operations: &[SchemaOperation],
) {
    for operation in operations {
        match operation {
            SchemaOperation::CreateTable(table) => {
                if let Some(existing) = tables.iter_mut().find(|t| t.name == table.name) {
                    *existing = table.clone();
                } else {
                    tables.push(table.clone());
                }
            }
            SchemaOperation::DropTable { name } => tables.retain(|t| &t.name != name),
            SchemaOperation::AddColumn { table, column } => {
                if let Some(existing) = tables.iter_mut().find(|t| &t.name == table) {
                    if !existing.columns.iter().any(|c| c.name == column.name) {
                        existing.columns.push(column.clone());
                    }
                }
            }
            SchemaOperation::DropColumn { table, column_name } => {
                if let Some(existing) = tables.iter_mut().find(|t| &t.name == table) {
                    existing.columns.retain(|c| &c.name != column_name);
                }
            }
            // These operations do not change InMemory's table declarations.
            // The committed-hop view follows that rule, not the final schema.
            SchemaOperation::RenameColumn { .. }
            | SchemaOperation::AddIndex(_)
            | SchemaOperation::DropIndex { .. }
            | SchemaOperation::Custom { .. }
            | SchemaOperation::RebuildTable { .. } => {}
        }
    }
}
