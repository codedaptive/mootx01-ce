// topology_wire_edge.rs — TopologyWireEdge: one live edge between drawers of the `/api/graph`
// room level, its words as the snapshot spells them. Twin of Swift TopologyWireEdge.

use serde::Serialize;

use crate::topology_level_edge_decode::TopologyLevelEdgeDecode;

/// A live edge. Absent keys are omitted, never null; the tunnel attributes appear only on
/// the tunnels the snapshot gave them to.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyWireEdge {
    pub source: String,
    pub target: String,
    pub edge_type: String,
    pub weight: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strength: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contested: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retired: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endorsed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensitivity: Option<String>,
}

impl TopologyWireEdge {
    /// The row for `edge`.
    pub fn new(edge: &TopologyLevelEdgeDecode) -> Self {
        Self {
            source: edge.source.clone(),
            target: edge.target.clone(),
            edge_type: edge.edge_type.clone(),
            weight: edge.weight,
            kind: edge.kind.clone(),
            lifecycle: edge.lifecycle.clone(),
            strength: edge.strength.clone(),
            contested: edge.contested,
            retired: edge.retired,
            endorsed: edge.endorsed,
            sensitivity: edge.sensitivity.clone(),
        }
    }
}
