// Typed UUID wrapper for snapshot identifiers under the node-tree model.
// Each snapshot in the snapshot registry carries a unique
// SnapshotId that distinguishes it from drawer IDs, node IDs,
// and estate IDs at the type level.

mod snapshot_id;
mod snapshot_id_impl;
mod display_for_snapshot_id;
mod snapshot_id_error;
mod display_for_snapshot_id_error;
mod error_for_snapshot_id_error;

pub use snapshot_id::SnapshotId;
pub use snapshot_id_error::SnapshotIdError;

#[cfg(test)]
mod tests;
