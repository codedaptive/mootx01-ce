//! `GraphPayload`: the GET /api/graph topology snapshot, and its `createdTs` serializer.

use serde::{Serialize, Serializer, ser::SerializeSeq};

use super::compact_edge::CompactEdge;
use super::graph_analytic_payload::GraphAnalyticPayload;
use super::graph_bridge_payload::GraphBridgePayload;
use super::graph_community_payload::GraphCommunityPayload;
use super::graph_fold_payload::GraphFoldPayload;

/// The Topology node-link snapshot (GET /api/graph).
///
/// ## Wire format
///
/// Nodes are encoded as parallel arrays to eliminate per-node key overhead:
///
///   `ids`          — `[String]` UUID per node
///   `communityId`  — `[i64]` Louvain community id per node
///   `centrality`   — `[f64]` eigenvalue-centrality in [0, 1] per node
///   `anomaly`      — `[bool]` anomaly flag per node
///   `createdTs`    — `[String?]` ISO-8601 ingest timestamp or null per node
///   `tombstoned`   — `{indexStr: ts}` SPARSE map (tombstoned nodes only)
///
/// Per-node classification codes are dictionary-encoded, same
/// rationale as the compact edges below — ~10^2 distinct codes vs up to 50k
/// nodes:
///
///   `codes`        — `[String]` deduped code dictionary, first-seen order
///   `codeIndex`    — `[i64]` index into `codes` per node, parallel to `ids`;
///                    `-1` means the node has no code
///
/// Edges are compact arrays-of-arrays:
///   `edges` — `[[si, ti, w, et, born?, dead?], ...]`
///
/// The per-object `"nodes"` key is not on the wire. See `StoredGraphPayload`
/// for the decode-only shape that reads governor-written snapshots.
///
/// CONTENT-SAFETY INVARIANT: all fields are metadata only — identifiers, integer
/// enums, float scores, ISO-8601 timestamps. No drawer text / KGFact predicates.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GraphPayload {
    /// Parallel node arrays.
    pub ids: Vec<String>,
    #[serde(rename = "communityId")]
    pub community_id: Vec<i64>,
    pub centrality: Vec<f64>,
    pub anomaly: Vec<bool>,
    /// createdTs parallel array — null entries serialize as JSON null.
    #[serde(rename = "createdTs",
            serialize_with = "serialize_option_vec")]
    pub created_ts: Vec<Option<String>>,
    /// Sparse tombstone map: string(nodeIndex) → ISO-8601 ts.
    pub tombstoned: std::collections::HashMap<String, String>,
    /// Deduped classification-code dictionary, first-seen order over the
    /// node array. Sized to the distinct-code count (~10^2), not
    /// the node count (up to 50k) — keeps the payload inside the 5 MB ceiling.
    pub codes: Vec<String>,
    /// Index into `codes` per node, parallel to `ids`. `-1` means the node
    /// carries no code (absent or empty `udcCode`).
    #[serde(rename = "codeIndex")]
    pub code_index: Vec<i64>,
    #[serde(rename = "positionQ16")]
    pub position_q16: String,
    pub representatives: Vec<usize>,
    /// Compact edges: each element serializes as [si, ti, w, et], with `born` and
    /// `dead` appended as integer offsets when present.
    pub edges: Vec<CompactEdge>,
    /// Shared epoch-second origin for factual CompactEdge time suffixes.
    #[serde(rename = "edgeTimeOrigin")]
    pub edge_time_origin: Option<i64>,
    pub communities: Vec<GraphCommunityPayload>,
    pub folds: Vec<GraphFoldPayload>,
    pub bridges: Vec<GraphBridgePayload>,
    #[serde(rename = "topologyVersion")]
    pub topology_version: i64,
    #[serde(rename = "coordinateFrameVersion")]
    pub coordinate_frame_version: i64,
    #[serde(rename = "viewLevel")]
    pub view_level: String,
    #[serde(rename = "focusKey")]
    pub focus_key: Option<String>,
    #[serde(rename = "activityIds")]
    pub activity_ids: Vec<String>,
    #[serde(rename = "activityKeys")]
    pub activity_keys: Vec<String>,
    #[serde(rename = "totalNodeCount")]
    pub total_node_count: usize,
    #[serde(rename = "totalEdgeCount")]
    pub total_edge_count: usize,
    #[serde(rename = "lodTruncated")]
    pub lod_truncated: bool,
    pub analytics: Vec<GraphAnalyticPayload>,
    #[serde(rename = "structurePending")]
    pub structure_pending: bool,
    pub pending: Vec<String>,
    #[serde(rename = "generatedTs")]
    pub generated_ts: Option<String>,
    pub estate: String,
    #[serde(rename = "snapshotTs")]
    pub snapshot_ts: String,
}

/// Serialize `Vec<Option<String>>` so each `None` becomes a JSON null.
fn serialize_option_vec<S>(v: &[Option<String>], s: S) -> Result<S::Ok, S::Error>
where S: Serializer {
    let mut seq = s.serialize_seq(Some(v.len()))?;
    for item in v {
        seq.serialize_element(item)?;
    }
    seq.end()
}
