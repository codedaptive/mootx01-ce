//! `GraphEdgePayload`: one stored topology-snapshot edge, decode-only, and its weight default.

use serde::Deserialize;

/// Stored edge shape decoded from governor-written topology_snapshots.
/// Absent-key-tolerant; decode-only.
///
/// `created_ts` is retained from governor snapshots so the compact public wire
/// can restore truthful explicit-edge replay. Derived bonds carry `None`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GraphEdgePayload {
    pub source: String,
    pub target: String,
    #[serde(rename = "edgeType", default)]
    pub edge_type: String,
    #[serde(default = "default_weight")]
    pub weight: f64,
    #[serde(rename = "createdTs", default)]
    pub created_ts: Option<String>,
    #[serde(rename = "tombstonedTs", default)]
    pub tombstoned_ts: Option<String>,
}

fn default_weight() -> f64 { 0.5 }
