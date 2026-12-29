use uuid::Uuid;

/// Compact node fields needed to prove drawer containment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventorySnapshotNode {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub display_name: String,
    pub lookup_name: String,
    pub depth: i32,
    pub lifecycle: i32,
    pub tombstoned_at: Option<i64>,
}
