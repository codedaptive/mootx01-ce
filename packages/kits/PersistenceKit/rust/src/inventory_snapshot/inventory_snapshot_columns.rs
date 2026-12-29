//! inventory_snapshot_columns: the ordered declared columns of one inventory table.

use super::InventorySnapshotResult;
use crate::error::StorageError;
use crate::types::ColumnType;
use crate::SchemaDeclaration;

/// Ordered declared columns for one inventory table. Snapshot reads use this
/// list rather than `SELECT *`, so their preflight and retained copy cover the
/// same explicit storage surface.
pub(crate) fn inventory_snapshot_columns(
    schema: Option<&SchemaDeclaration>,
    table: &str,
) -> InventorySnapshotResult<Vec<(String, ColumnType)>> {
    let declaration = schema
        .and_then(|schema| schema.tables.iter().find(|candidate| candidate.name == table))
        .ok_or_else(|| StorageError::InvalidConfiguration {
            reason: format!("inventory snapshot requires declared {table} table"),
        })?;
    let mut columns: Vec<(String, ColumnType)> = declaration
        .columns
        .iter()
        .map(|column| (column.name.clone(), column.column_type))
        .collect();
    columns.extend(
        declaration
            .generated_columns
            .iter()
            .map(|column| (column.name.clone(), column.column_type)),
    );
    Ok(columns)
}
