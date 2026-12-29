/// Aggregate count for a single room inside a wing — produced by
/// `list_rooms`. As with `WingSummary`, this is a computed projection
/// over drawer rows; there is no `rooms` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomSummary {
    /// The wing this room belongs to.
    pub wing: String,

    /// The room name, as it appears on drawer rows.
    pub name: String,

    /// Number of non-tombstoned drawers in this room.
    pub drawer_count: i64,
}
