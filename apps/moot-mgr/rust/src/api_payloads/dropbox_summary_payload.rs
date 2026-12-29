//! `DropboxSummaryPayload`: one dropbox's activity row (GET /api/server `byDropbox`).

use serde::{Deserialize, Serialize};

/// Per-dropbox activity summary for the Connects tab and Overview observer panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropboxSummaryPayload {
    pub name: String,
    #[serde(rename = "metricCount")]
    pub metric_count: i64,
    #[serde(rename = "eventCount")]
    pub event_count: i64,
    /// ISO-8601 UTC timestamp of the most-recent sample from this dropbox, or
    /// null when none.
    #[serde(rename = "lastSeenISO")]
    pub last_seen_iso: Option<String>,
}
