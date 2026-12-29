/// Aggregate count for a single wing — produced by `list_wings`.
///
/// Wings are node rows in the `nodes` table; drawers
/// reference their parent node (a room, or a chest under one) via `parent_node_id`.
/// This summary is a computed projection over the node tree. Counts reflect
/// non-tombstoned drawers only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WingSummary {
    /// The wing name, as it appears on drawer rows.
    pub name: String,

    /// Number of non-tombstoned drawers in this wing.
    pub drawer_count: i64,

    /// Number of distinct room names found inside this wing,
    /// counting only non-tombstoned drawers.
    pub room_count: i64,
}
