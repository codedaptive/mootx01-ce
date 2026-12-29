//! enforce_row_limit: refuses a table whose row count passes the per-table limit.

use super::{InventorySnapshotError, InventorySnapshotLimits, InventorySnapshotResult};

pub(crate) fn enforce_row_limit(
    table: &str,
    count: usize,
    limits: InventorySnapshotLimits,
) -> InventorySnapshotResult<()> {
    if count > limits.max_rows_per_table {
        return Err(InventorySnapshotError::RowLimitExceeded {
            table: table.to_owned(),
            limit: limits.max_rows_per_table,
        });
    }
    Ok(())
}
