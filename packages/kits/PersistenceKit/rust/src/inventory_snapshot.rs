//! Strict, bounded capture of the Locus inventory tables.
//!
//! This is intentionally a persistence primitive rather than an ARIA state
//! identity. It returns a consistent copy of `drawers` and `nodes`, or fails
//! without returning a partial snapshot. The callers own filtering,
//! authorization, and cryptographic identity construction.

mod enforce_row_limit;
mod inventory_snapshot_builder;
mod inventory_snapshot_columns;
mod inventory_snapshot_drawers_table;
mod inventory_snapshot_error;
mod inventory_snapshot_limits;
mod inventory_snapshot_max_rows_per_table;
mod inventory_snapshot_max_serialized_bytes;
mod inventory_snapshot_nodes_table;
mod inventory_snapshot_result;
mod serialized_storage_values_bytes;
mod snapshot;

pub(crate) use enforce_row_limit::enforce_row_limit;
pub(crate) use inventory_snapshot_builder::InventorySnapshotBuilder;
pub(crate) use inventory_snapshot_columns::inventory_snapshot_columns;
pub use inventory_snapshot_drawers_table::INVENTORY_SNAPSHOT_DRAWERS_TABLE;
pub use inventory_snapshot_error::InventorySnapshotError;
pub use inventory_snapshot_limits::InventorySnapshotLimits;
pub use inventory_snapshot_max_rows_per_table::INVENTORY_SNAPSHOT_MAX_ROWS_PER_TABLE;
pub use inventory_snapshot_max_serialized_bytes::INVENTORY_SNAPSHOT_MAX_SERIALIZED_BYTES;
pub use inventory_snapshot_nodes_table::INVENTORY_SNAPSHOT_NODES_TABLE;
pub use inventory_snapshot_result::InventorySnapshotResult;
pub(crate) use serialized_storage_values_bytes::{serialized_storage_row_bytes, serialized_storage_values_bytes};
pub use snapshot::InventorySnapshot;

#[cfg(test)]
mod canonical_length_tests;
