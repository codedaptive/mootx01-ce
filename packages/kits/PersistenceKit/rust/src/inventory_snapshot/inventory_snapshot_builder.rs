//! InventorySnapshotBuilder: the backend-local accumulator that checks bytes before it keeps a row.

use super::{
    enforce_row_limit, serialized_storage_row_bytes, serialized_storage_values_bytes, InventorySnapshot,
    InventorySnapshotError, InventorySnapshotLimits, InventorySnapshotResult, INVENTORY_SNAPSHOT_DRAWERS_TABLE,
    INVENTORY_SNAPSHOT_NODES_TABLE,
};
use crate::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;

/// Backend-local accumulator. It makes the byte check before retaining a row,
/// so an error drops the entire in-progress snapshot.
pub(crate) struct InventorySnapshotBuilder {
    limits: InventorySnapshotLimits,
    drawers: Vec<StorageRow>,
    nodes: Vec<StorageRow>,
    serialized_row_bytes: usize,
}

impl InventorySnapshotBuilder {
    pub(crate) fn new(
        limits: InventorySnapshotLimits,
        drawer_count: usize,
        node_count: usize,
    ) -> InventorySnapshotResult<Self> {
        enforce_row_limit(INVENTORY_SNAPSHOT_DRAWERS_TABLE, drawer_count, limits)?;
        enforce_row_limit(INVENTORY_SNAPSHOT_NODES_TABLE, node_count, limits)?;
        Ok(Self {
            limits,
            drawers: Vec::with_capacity(drawer_count),
            nodes: Vec::with_capacity(node_count),
            serialized_row_bytes: 0,
        })
    }

    pub(crate) fn push_drawer(&mut self, row: StorageRow) -> InventorySnapshotResult<()> {
        self.push(INVENTORY_SNAPSHOT_DRAWERS_TABLE, row)
    }

    pub(crate) fn push_node(&mut self, row: StorageRow) -> InventorySnapshotResult<()> {
        self.push(INVENTORY_SNAPSHOT_NODES_TABLE, row)
    }

    /// Account against a borrowed stored row before cloning its values into
    /// the retained snapshot.
    pub(crate) fn copy_drawer_values(
        &mut self,
        values: &BTreeMap<String, TypedValue>,
    ) -> InventorySnapshotResult<()> {
        self.copy_values(INVENTORY_SNAPSHOT_DRAWERS_TABLE, values)
    }

    pub(crate) fn copy_node_values(
        &mut self,
        values: &BTreeMap<String, TypedValue>,
    ) -> InventorySnapshotResult<()> {
        self.copy_values(INVENTORY_SNAPSHOT_NODES_TABLE, values)
    }

    fn push(&mut self, table: &str, row: StorageRow) -> InventorySnapshotResult<()> {
        let row_bytes = serialized_storage_row_bytes(&row);
        self.reserve(table, row_bytes)?;
        match table {
            INVENTORY_SNAPSHOT_DRAWERS_TABLE => self.drawers.push(row),
            INVENTORY_SNAPSHOT_NODES_TABLE => self.nodes.push(row),
            _ => unreachable!("inventory snapshot only admits drawers and nodes"),
        }
        Ok(())
    }

    fn copy_values(
        &mut self,
        table: &str,
        values: &BTreeMap<String, TypedValue>,
    ) -> InventorySnapshotResult<()> {
        self.reserve(table, serialized_storage_values_bytes(values))?;
        match table {
            INVENTORY_SNAPSHOT_DRAWERS_TABLE => self.drawers.push(StorageRow::new(values.clone())),
            INVENTORY_SNAPSHOT_NODES_TABLE => self.nodes.push(StorageRow::new(values.clone())),
            _ => unreachable!("inventory snapshot only admits drawers and nodes"),
        }
        Ok(())
    }

    fn reserve(&mut self, _table: &str, row_bytes: usize) -> InventorySnapshotResult<()> {
        let total = self.serialized_row_bytes.checked_add(row_bytes).ok_or(
            InventorySnapshotError::ByteLimitExceeded {
                limit: self.limits.max_serialized_bytes,
            },
        )?;
        if total > self.limits.max_serialized_bytes {
            return Err(InventorySnapshotError::ByteLimitExceeded {
                limit: self.limits.max_serialized_bytes,
            });
        }
        self.serialized_row_bytes = total;
        Ok(())
    }

    pub(crate) fn finish(self) -> InventorySnapshot {
        InventorySnapshot {
            drawers: self.drawers,
            nodes: self.nodes,
            serialized_row_bytes: self.serialized_row_bytes,
        }
    }
}
