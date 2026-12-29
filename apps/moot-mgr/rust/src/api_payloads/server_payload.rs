//! `ServerPayload`: the GET /api/server reply.

use serde::{Deserialize, Serialize};

use super::dropbox_summary_payload::DropboxSummaryPayload;

/// Server / process / monitoring-state summary (GET /api/server). Server-metric
/// fields are `None` when no matching server.* or substrate.* sample exists; the dashboard
/// renders n/a for them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerPayload {
    #[serde(rename = "monitoringEnabled")]
    pub monitoring_enabled: bool,
    #[serde(rename = "uptimeSeconds")]
    pub uptime_seconds: i64,
    #[serde(rename = "estateCount")]
    pub estate_count: i64,
    #[serde(rename = "totalMetrics")]
    pub total_metrics: i64,
    #[serde(rename = "totalEvents")]
    pub total_events: i64,
    #[serde(rename = "storeSizeBytes")]
    pub store_size_bytes: i64,
    #[serde(rename = "storePageCount")]
    pub store_page_count: Option<i32>,
    #[serde(rename = "storeFreelistPageCount")]
    pub store_freelist_page_count: Option<i32>,
    #[serde(rename = "storeWalFrameCount")]
    pub store_wal_frame_count: Option<i32>,
    #[serde(rename = "storeCacheHitRatio")]
    pub store_cache_hit_ratio: Option<f64>,
    #[serde(rename = "storeTransactionCommitCount")]
    pub store_transaction_commit_count: Option<i64>,
    #[serde(rename = "storeRowCount")]
    pub store_row_count: Option<i64>,
    #[serde(rename = "rssMb")]
    pub rss_mb: Option<f64>,
    #[serde(rename = "cpuUserMs")]
    pub cpu_user_ms: Option<f64>,
    #[serde(rename = "rpcCount")]
    pub rpc_count: Option<i64>,
    pub connections: Option<i64>,
    #[serde(rename = "protoVersion")]
    pub proto_version: Option<String>,
    #[serde(rename = "kernelBackend")]
    pub kernel_backend: Option<String>,
    #[serde(rename = "rpcRate")]
    pub rpc_rate: Option<f64>,
    #[serde(rename = "cpuPct")]
    pub cpu_pct: Option<f64>,
    #[serde(rename = "byDropbox")]
    pub by_dropbox: Vec<DropboxSummaryPayload>,
    pub capabilities: Vec<String>,
}
