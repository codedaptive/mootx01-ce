use crate::api_payloads::{
    GraphBridgePayload, GraphCommunityPayload, GraphEdgePayload, GraphFoldPayload, GraphNodePayload,
};

/// What the topology snapshot read yields for `graph_payload`. `Default` is the
/// no-snapshot state: no structure, `structure_pending` with its honest reason.
pub(super) struct TopologyRead {
    pub(super) nodes: Vec<GraphNodePayload>,
    pub(super) edges: Vec<GraphEdgePayload>,
    pub(super) folds: Vec<GraphFoldPayload>,
    pub(super) bridges: Vec<GraphBridgePayload>,
    /// The governor's enriched community descriptors. `None` keeps the
    /// count-only local rollup (no snapshot, or one that predates the field).
    pub(super) communities: Option<Vec<GraphCommunityPayload>>,
    pub(super) topology_version: i64,
    pub(super) coordinate_frame_version: i64,
    pub(super) structure_pending: bool,
    pub(super) generated_ts: Option<String>,
    pub(super) pending: Vec<String>,
}
