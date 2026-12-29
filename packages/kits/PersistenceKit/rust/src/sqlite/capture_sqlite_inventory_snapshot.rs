//! The inventory snapshot of a SQLite estate.

use super::*;

pub(super) fn capture_sqlite_inventory_snapshot(
    inner: &mut Inner,
    encryption_config: &EstateEncryptionConfig,
    limits: InventorySnapshotLimits,
) -> InventorySnapshotResult<InventorySnapshot> {
    let drawer_count = sqlite_snapshot_row_count(&inner.conn, INVENTORY_SNAPSHOT_DRAWERS_TABLE, limits)?;
    let node_count = sqlite_snapshot_row_count(&inner.conn, INVENTORY_SNAPSHOT_NODES_TABLE, limits)?;
    let mut snapshot = InventorySnapshotBuilder::new(limits, drawer_count, node_count)?;
    let drawer_columns = inventory_snapshot_columns(inner.schema.as_ref(), INVENTORY_SNAPSHOT_DRAWERS_TABLE)?;
    let node_columns = inventory_snapshot_columns(inner.schema.as_ref(), INVENTORY_SNAPSHOT_NODES_TABLE)?;
    // The lower-bound query reads only stored lengths. It cannot reject an
    // exact-fit canonical row; when expansion is uncertain, the bounded row
    // stream below performs exact accounting before retaining each row.
    let drawer_preflight = sqlite_snapshot_raw_lower_bound_bytes(
        &inner.conn,
        INVENTORY_SNAPSHOT_DRAWERS_TABLE,
        &drawer_columns,
        encryption_config,
    )?;
    let node_preflight = sqlite_snapshot_raw_lower_bound_bytes(
        &inner.conn,
        INVENTORY_SNAPSHOT_NODES_TABLE,
        &node_columns,
        encryption_config,
    )?;
    if drawer_preflight
        .checked_add(node_preflight)
        .filter(|total| *total <= limits.max_serialized_bytes())
        .is_none()
    {
        return Err(InventorySnapshotError::ByteLimitExceeded {
            limit: limits.max_serialized_bytes(),
        });
    }
    sqlite_snapshot_rows(
        inner,
        encryption_config,
        INVENTORY_SNAPSHOT_DRAWERS_TABLE,
        &drawer_columns,
        &mut snapshot,
        InventorySnapshotBuilder::push_drawer,
    )?;
    sqlite_snapshot_rows(
        inner,
        encryption_config,
        INVENTORY_SNAPSHOT_NODES_TABLE,
        &node_columns,
        &mut snapshot,
        InventorySnapshotBuilder::push_node,
    )?;
    Ok(snapshot.finish())
}
