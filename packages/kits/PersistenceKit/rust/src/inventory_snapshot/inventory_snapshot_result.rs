//! InventorySnapshotResult: the result alias of a capture.

use super::InventorySnapshotError;

pub type InventorySnapshotResult<T> = Result<T, InventorySnapshotError>;
