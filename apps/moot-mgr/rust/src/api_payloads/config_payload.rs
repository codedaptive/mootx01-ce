//! `ConfigPayload`: the GET /api/config reply.

use serde::{Deserialize, Serialize};

/// Current monitoring configuration (GET /api/config).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigPayload {
    #[serde(rename = "monitoringEnabled")]
    pub monitoring_enabled: bool,
    #[serde(rename = "retentionSeconds")]
    pub retention_seconds: i64,
    /// ISO-8601 UTC timestamp the last retention pass rolled off data older than,
    /// or the epoch-zero sentinel if none has run.
    #[serde(rename = "retentionCutoff")]
    pub retention_cutoff: String,
    /// The dashboard's default topology view id; always a known view ("b" by default).
    #[serde(rename = "topologyDefaultView")]
    pub topology_default_view: String,
}
