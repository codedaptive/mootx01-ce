use uuid::Uuid;

/// Compact drawer fields needed by inventory projections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventorySnapshotDrawer {
    pub id: String,
    pub lineage_id: Uuid,
    /// The drawer's parent node: its room, or a chest under its room (ADR-026).
    pub parent_node_id: Uuid,
    pub filed_at: i64,
    /// When the memory's event happened (the drawer's `eventTime`); every
    /// list row the AI picks from carries it.
    pub event_time: i64,
    pub tombstoned_at: Option<i64>,
    pub provenance: i64,
    pub adjective_bitmap: i64,
    pub subject: Option<String>,
}
