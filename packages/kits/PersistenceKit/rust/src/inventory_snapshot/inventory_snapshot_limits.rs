//! InventorySnapshotLimits: the hard limits a capture applies, never above production.

use super::{InventorySnapshotError, InventorySnapshotResult, INVENTORY_SNAPSHOT_MAX_ROWS_PER_TABLE, INVENTORY_SNAPSHOT_MAX_SERIALIZED_BYTES};

/// Hard limits applied while each backend reads or copies the inventory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InventorySnapshotLimits {
    pub(super) max_rows_per_table: usize,
    pub(super) max_serialized_bytes: usize,
}

impl InventorySnapshotLimits {
    pub const PRODUCTION: Self = Self {
        max_rows_per_table: INVENTORY_SNAPSHOT_MAX_ROWS_PER_TABLE,
        max_serialized_bytes: INVENTORY_SNAPSHOT_MAX_SERIALIZED_BYTES,
    };

    pub const fn production() -> Self {
        Self::PRODUCTION
    }

    /// Construct limits that can only tighten the production ceiling.
    pub fn new(
        max_rows_per_table: usize,
        max_serialized_bytes: usize,
    ) -> InventorySnapshotResult<Self> {
        if max_rows_per_table > INVENTORY_SNAPSHOT_MAX_ROWS_PER_TABLE {
            return Err(InventorySnapshotError::LimitExceedsProduction {
                limit: "max_rows_per_table".to_owned(),
                requested: max_rows_per_table,
                maximum: INVENTORY_SNAPSHOT_MAX_ROWS_PER_TABLE,
            });
        }
        if max_serialized_bytes > INVENTORY_SNAPSHOT_MAX_SERIALIZED_BYTES {
            return Err(InventorySnapshotError::LimitExceedsProduction {
                limit: "max_serialized_bytes".to_owned(),
                requested: max_serialized_bytes,
                maximum: INVENTORY_SNAPSHOT_MAX_SERIALIZED_BYTES,
            });
        }
        Ok(Self {
            max_rows_per_table,
            max_serialized_bytes,
        })
    }

    pub const fn max_rows_per_table(self) -> usize {
        self.max_rows_per_table
    }

    pub const fn max_serialized_bytes(self) -> usize {
        self.max_serialized_bytes
    }
}

impl Default for InventorySnapshotLimits {
    fn default() -> Self {
        Self::PRODUCTION
    }
}
