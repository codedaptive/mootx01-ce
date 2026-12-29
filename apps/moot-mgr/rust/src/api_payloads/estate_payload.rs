//! `EstatePayload`: one estate's event-derived rollup (GET /api/estates).

use serde::{Deserialize, Serialize};

use super::queue_stats::QueueStats;

/// One estate's rollup (GET /api/estates). Estate attribution is event-derived:
/// the estate id comes from event samples, not metric samples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstatePayload {
    pub id: String,
    #[serde(rename = "eventCount")]
    pub event_count: i64,
    #[serde(rename = "lastEventTs")]
    pub last_event_ts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue: Option<QueueStats>,
}
