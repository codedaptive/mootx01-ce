//! `GraphNodePayload`: one stored topology-snapshot node, decode-only.

use serde::Deserialize;

/// One graph node (GET /api/graph, from the stored topology snapshot). Decoded
/// from governor-written topology_snapshots; absent-key-tolerant, decode-only.
///
/// Absent keys take their defaults. A snapshot that carries keys this struct does
/// not name, such as `nounType` or `lastActiveTs`, still decodes: serde ignores
/// unknown keys here, and the struct has no field for either one.
///
/// `udc_code` is the node's FDC/UDC classification code, decoded tolerantly:
/// an absent key → `None`. It is dictionary-encoded onto the compact
/// `/api/graph` wire (`codes`/`code_index` on `GraphPayload`, built in
/// `MootManager::graph_payload`), never re-emitted per-node.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GraphNodePayload {
    pub id: String,
    #[serde(rename = "communityId", default)]
    pub community_id: i64,
    #[serde(default)]
    pub centrality: f64,
    #[serde(default)]
    pub anomaly: bool,
    #[serde(rename = "createdTs", default)]
    pub created_ts: Option<String>,
    #[serde(rename = "tombstonedTs", default)]
    pub tombstoned_ts: Option<String>,
    #[serde(rename = "udcCode", default)]
    pub udc_code: Option<String>,
    #[serde(rename = "communityKey", default)]
    pub community_key: Option<String>,
    #[serde(rename = "foldKey", default)]
    pub fold_key: Option<String>,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub z: Option<f64>,
    #[serde(default)]
    pub representative: bool,
}
