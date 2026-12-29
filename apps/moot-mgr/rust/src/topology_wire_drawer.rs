// topology_wire_drawer.rs — TopologyWireDrawer: one drawer of the `/api/graph` room level.
// Twin of Swift TopologyWireDrawer.
//
// A drawer never carries a label. Its `udcCode` is sent only when its sensitivity tier is
// "normal" or "elevated"; an absent or any other tier withholds it (fail closed).

use serde::Serialize;

use crate::topology_level_node_decode::TopologyLevelNodeDecode;

/// A drawer placed in the focused room. Absent keys are omitted, never null.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyWireDrawer {
    pub id: String,
    pub room_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chest_group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_ts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_active_ts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tombstoned_ts: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensitivity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<String>,
    pub fact_count: i64,
    pub centrality: f64,
    pub community_id: i64,
    pub representative: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udc_code: Option<String>,
}

impl TopologyWireDrawer {
    /// The row for `node`, a drawer placed in room `room_id`.
    pub fn new(node: &TopologyLevelNodeDecode, room_id: &str) -> Self {
        let code_shown = matches!(node.sensitivity.as_deref(), Some("normal" | "elevated"));
        Self {
            id: node.id.clone(),
            room_id: room_id.to_string(),
            chest_group_id: node.chest_group_id.clone(),
            created_ts: node.created_ts.clone(),
            last_active_ts: node.last_active_ts.clone(),
            tombstoned_ts: node.tombstoned_ts.clone(),
            sensitivity: node.sensitivity.clone(),
            trust: node.trust.clone(),
            state: node.state.clone(),
            confidence: node.confidence.clone(),
            fact_count: node.fact_count,
            centrality: node.centrality,
            community_id: node.community_id,
            representative: node.representative,
            udc_code: node.udc_code.clone().filter(|_| code_shown),
        }
    }
}
