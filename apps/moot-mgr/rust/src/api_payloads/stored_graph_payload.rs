//! `StoredGraphPayload`: the decodable envelope of a stored topology snapshot.

use serde::Deserialize;

use super::aria_community_descriptor::AriaCommunityDescriptor;
use super::aria_fold_descriptor::AriaFoldDescriptor;
use super::graph_bridge_payload::GraphBridgePayload;
use super::graph_edge_payload::GraphEdgePayload;
use super::graph_node_payload::GraphNodePayload;

/// The decodable envelope for a stored topology snapshot (what the governor
/// writes into `topology_snapshots`). Only the fields moot-mgr composes into
/// `GraphPayload` are decoded.
#[derive(Debug, Clone, Deserialize)]
pub struct StoredGraphPayload {
    #[serde(default)]
    pub nodes: Vec<GraphNodePayload>,
    #[serde(default)]
    pub edges: Vec<GraphEdgePayload>,
    #[serde(rename = "structurePending", default)]
    pub structure_pending: bool,
    #[serde(rename = "generatedTs", default)]
    pub generated_ts: Option<String>,
    /// Governor community descriptors (community enrichment). None when the snapshot
    /// predates the communities field — the count-only local rollup then
    /// stays in effect.
    #[serde(default)]
    pub communities: Option<Vec<AriaCommunityDescriptor>>,
    #[serde(rename = "topologyVersion", default)]
    pub topology_version: Option<i64>,
    #[serde(rename = "coordinateFrameVersion", default)]
    pub coordinate_frame_version: Option<i64>,
    #[serde(default)]
    pub folds: Vec<AriaFoldDescriptor>,
    #[serde(default)]
    pub bridges: Vec<GraphBridgePayload>,
}
