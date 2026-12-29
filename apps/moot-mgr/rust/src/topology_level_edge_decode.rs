// topology_level_edge_decode.rs — TopologyLevelEdgeDecode: one stored snapshot edge as the
// `/api/graph` v4 levels read it. Twin of Swift TopologyLevelEdgeDecode.
//
// Every field but `source`, `target` and `edgeType` is optional, and a null reads as absent.
// The Rust governor writes `createdTs: null` and the Swift one omits it; the levels never read
// it.

use serde::Deserialize;

use crate::topology_null_as_default::topology_null_as_default;

/// One snapshot edge.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyLevelEdgeDecode {
    pub source: String,
    pub target: String,
    pub edge_type: String,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub weight: f64,
    #[serde(default)]
    pub tombstoned_ts: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub lifecycle: Option<String>,
    #[serde(default)]
    pub strength: Option<String>,
    #[serde(default)]
    pub contested: Option<bool>,
    #[serde(default)]
    pub retired: Option<bool>,
    #[serde(default)]
    pub endorsed: Option<bool>,
    #[serde(default)]
    pub sensitivity: Option<String>,
}

impl TopologyLevelEdgeDecode {
    /// An edge is live while its `tombstonedTs` is null or absent.
    pub fn is_live(&self) -> bool {
        self.tombstoned_ts.is_none()
    }

    /// Whether the edge counts toward the containers' tallies and the bridges.
    pub fn is_tunnel_or_kg_fact(&self) -> bool {
        matches!(self.edge_type.as_str(), "tunnel" | "kgFact")
    }
}
