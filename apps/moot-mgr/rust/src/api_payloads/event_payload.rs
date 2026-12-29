//! `EventPayload`: one recorded event row (GET /api/events, the SSE tail).

use serde::{Deserialize, Serialize};

/// One recorded event row, projected for the Activity view / SSE stream (GET
/// /api/events). Metadata only — no rung content.
///
/// `drawerId` is always present on the wire (explicit null when absent) to match
/// the drawer-id wire contract; an empty estate row id projects to null, never "".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventPayload {
    pub ts: String,
    pub kind: String,
    #[serde(rename = "nounType")]
    pub noun_type: i64,
    pub estate: String,
    pub dropbox: String,
    #[serde(rename = "drawerId")]
    pub drawer_id: Option<String>,
}
