//! InventorySnapshot: the captured copy of the drawers and node rows.

use crate::types::StorageRow;

/// Immutable-at-capture copy of the drawers and node rows.
#[derive(Debug, Clone)]
pub struct InventorySnapshot {
    pub drawers: Vec<StorageRow>,
    pub nodes: Vec<StorageRow>,
    pub(super) serialized_row_bytes: usize,
}

impl InventorySnapshot {
    pub fn serialized_row_bytes(&self) -> usize {
        self.serialized_row_bytes
    }
}
