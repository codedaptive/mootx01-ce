//! `GraphAnalyticPayload`: one VizGraph analytic-signal row of `GraphPayload`.

use serde::{Deserialize, Serialize};

/// One VizGraph analytic-signal summary row (nested in GraphPayload).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphAnalyticPayload {
    pub estate: String,
    pub signal: String,
    pub value: f64,
    pub ts: String,
    #[serde(rename = "sampleCount")]
    pub sample_count: i64,
}
