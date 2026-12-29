use super::InventorySnapshotDrawer;

/// A drawer whose room, wing, and estate-root ancestry was verified in one
/// captured snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventorySnapshotEntry {
    pub drawer: InventorySnapshotDrawer,
    pub room: String,
    pub wing: String,
    pub root: String,
}
