//! Strict, compact decoding of a captured drawers/nodes inventory snapshot.
//!
//! This is deliberately separate from scan decoding. Scan paths preserve
//! availability by skipping corrupt rows or accepting historical fallbacks;
//! an inventory surface must instead reject a snapshot it cannot account for.

mod decode_drawer_row;
mod decode_inventory_snapshot;
mod decode_node_row;
mod helpers;
mod inventory_snapshot_decode_error;
mod inventory_snapshot_decode_error_display;
mod inventory_snapshot_decode_error_error;
mod inventory_snapshot_drawer;
mod inventory_snapshot_drawer_eligibility;
mod inventory_snapshot_entry;
mod inventory_snapshot_node;

pub use self::decode_drawer_row::decode_drawer_row;
pub use self::decode_inventory_snapshot::decode_inventory_snapshot;
pub use self::decode_node_row::decode_node_row;
pub use self::inventory_snapshot_decode_error::InventorySnapshotDecodeError;
pub use self::inventory_snapshot_drawer::InventorySnapshotDrawer;
pub use self::inventory_snapshot_entry::InventorySnapshotEntry;
pub use self::inventory_snapshot_node::InventorySnapshotNode;
