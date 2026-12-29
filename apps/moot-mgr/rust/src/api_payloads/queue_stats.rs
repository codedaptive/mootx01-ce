//! `QueueStats`: one estate's queue backpressure snapshot.

use serde::{Deserialize, Serialize};

/// Queue backpressure snapshot for one estate (nested in EstatePayload). All
/// fields optional — absent when no queue samples exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueueStats {
    pub depth: Option<f64>,
    #[serde(rename = "drainCount")]
    pub drain_count: Option<f64>,
    #[serde(rename = "idleNonempty")]
    pub idle_nonempty: Option<bool>,
    #[serde(rename = "latencyP50Ms")]
    pub latency_p50_ms: Option<f64>,
    #[serde(rename = "latencyP95Ms")]
    pub latency_p95_ms: Option<f64>,
    #[serde(rename = "headOfLineAgeS")]
    pub head_of_line_age_s: Option<f64>,
    #[serde(rename = "gateAdmitCount")]
    pub gate_admit_count: Option<f64>,
    #[serde(rename = "gateRejectCount")]
    pub gate_reject_count: Option<f64>,
}
