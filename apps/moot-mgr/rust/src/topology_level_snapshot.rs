// topology_level_snapshot.rs — TopologyLevelSnapshot: a stored topology snapshot decoded for
// the `/api/graph` v4 levels, and where its drawers sit. Twin of Swift TopologyLevelSnapshot.
//
// It decodes the snapshot bytes with the levels' own light types; the full payload's
// GraphNodePayload and GraphEdgePayload drop the containment fields the levels need.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::topology_level_container_decode::TopologyLevelContainerDecode;
use crate::topology_level_edge_decode::TopologyLevelEdgeDecode;
use crate::topology_level_node_decode::TopologyLevelNodeDecode;

use crate::topology_null_as_default::topology_null_as_default;

/// One decoded, non-pending snapshot. Wings, rooms and chest groups keep the snapshot's
/// order (GLK tree pre-order); a snapshot older than containment has none of them, and a null
/// array reads as an empty one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyLevelSnapshot {
    pub nodes: Vec<TopologyLevelNodeDecode>,
    pub edges: Vec<TopologyLevelEdgeDecode>,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub wings: Vec<TopologyLevelContainerDecode>,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub rooms: Vec<TopologyLevelContainerDecode>,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub chest_groups: Vec<TopologyLevelContainerDecode>,
    #[serde(default)]
    pub generated_ts: Option<String>,
    #[serde(default)]
    structure_pending: Option<bool>,
}

impl TopologyLevelSnapshot {
    /// Decode `data`, a stored snapshot's JSON. `None` when it does not decode (`nodes` or
    /// `edges` missing, a node without `id`, an edge without `source`, `target` or
    /// `edgeType`, a container without `id`) or says `"structurePending": true`.
    pub fn read(data: &[u8]) -> Option<Self> {
        let snapshot: Self = serde_json::from_slice(data).ok()?;
        (snapshot.structure_pending != Some(true)).then_some(snapshot)
    }

    /// The drawers in the snapshot, placed or not.
    pub fn total_drawer_count(&self) -> usize {
        self.nodes.iter().filter(|node| node.is_drawer()).count()
    }

    /// Each placed drawer's id mapped to its room id and, when the room's `wingId` names a
    /// wing of the snapshot, that wing's id (the first room listed under an id decides). A drawer whose `roomId` is absent or names no
    /// room is placed nowhere.
    pub fn placement(&self) -> HashMap<&str, (&str, Option<&str>)> {
        let wings: HashSet<&str> = self.wings.iter().map(|wing| wing.id.as_str()).collect();
        let mut rooms: HashMap<&str, Option<&str>> = HashMap::new();
        for room in &self.rooms {
            rooms.entry(room.id.as_str()).or_insert(room.wing_id.as_deref().filter(|id| wings.contains(id)));
        }
        self.nodes
            .iter()
            .filter(|node| node.is_drawer())
            .filter_map(|node| {
                let (room, wing) = rooms.get_key_value(node.room_id.as_deref()?)?;
                Some((node.id.as_str(), (*room, *wing)))
            })
            .collect()
    }

    /// The edges whose `tombstonedTs` is null or absent, in snapshot order.
    pub fn live_edges(&self) -> impl Iterator<Item = &TopologyLevelEdgeDecode> {
        self.edges.iter().filter(|edge| edge.is_live())
    }
}
