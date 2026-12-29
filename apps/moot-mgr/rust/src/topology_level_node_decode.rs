// topology_level_node_decode.rs — TopologyLevelNodeDecode: one stored snapshot node as the
// `/api/graph` v4 levels read it. Twin of Swift TopologyLevelNodeDecode.
//
// Every field but `id` is optional, and a null reads as absent: older snapshots lack the
// containment and drawer words, and the Rust governor omits `trust`/`state`/`confidence` on a
// node with no drawer row.

use serde::Deserialize;

use crate::topology_null_as_default::topology_null_as_default;

/// One snapshot node; the levels place and serve the ones that are drawers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyLevelNodeDecode {
    pub id: String,
    #[serde(default)]
    pub noun_type: Option<i64>,
    #[serde(default)]
    pub room_id: Option<String>,
    #[serde(default)]
    pub chest_group_id: Option<String>,
    #[serde(default)]
    pub created_ts: Option<String>,
    #[serde(default)]
    pub last_active_ts: Option<String>,
    #[serde(default)]
    pub tombstoned_ts: Option<String>,
    #[serde(default)]
    pub sensitivity: Option<String>,
    #[serde(default)]
    pub trust: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub fact_count: i64,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub centrality: f64,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub community_id: i64,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub representative: bool,
    #[serde(default)]
    pub udc_code: Option<String>,
}

impl TopologyLevelNodeDecode {
    /// A drawer is a node with `nounType` 0 or with no `nounType`.
    pub fn is_drawer(&self) -> bool {
        matches!(self.noun_type, None | Some(0))
    }
}
