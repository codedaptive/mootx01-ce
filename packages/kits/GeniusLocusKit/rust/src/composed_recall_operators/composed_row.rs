// ComposedRow: one gathered memory as the sequence and select slots read it.

use serde::{Deserialize, Serialize};

/// One gathered memory as the sequence and select slots read it: its id,
/// event time and placement. No body: bodies are read once, by
/// `hydrate_units`, for what is returned.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedRow {
    /// The drawer's storage id, spelled as the estate stores it.
    pub id: String,
    /// The drawer's event time, epoch seconds (never `filed_at`).
    pub event_time: i64,
    /// The wing of the drawer's room.
    pub wing: String,
    /// The drawer's room.
    pub room: String,
}
