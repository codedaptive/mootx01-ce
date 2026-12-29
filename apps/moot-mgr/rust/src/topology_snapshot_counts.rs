// topology_snapshot_counts.rs — TopologySnapshotCounts: the counts `GET /api/topology/estates`
// reads from one stored topology snapshot. Twin of Swift TopologySnapshotCounts.
//
// The decoder reads only the fields it counts, never the full node and edge payloads, so a
// large snapshot costs one light parse per estate.

use serde::de::IgnoredAny;
use serde::Deserialize;

use crate::topology_edge_counts::TopologyEdgeCounts;

/// The counts of one snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopologySnapshotCounts {
    /// Nodes whose `nounType` is 0 (drawers).
    pub drawer_count: usize,
    /// Length of the `wings` array; 0 when it is absent.
    pub wing_count: usize,
    /// Length of the `rooms` array; 0 when it is absent.
    pub room_count: usize,
    /// Length of the `communities` array; 0 when it is absent.
    pub community_count: usize,
    pub edge_counts: TopologyEdgeCounts,
    /// The snapshot's `generatedTs`, as written; `None` when absent.
    pub generated_ts: Option<String>,
}

#[derive(Deserialize)]
struct Snapshot {
    nodes: Vec<Node>,
    #[serde(default)]
    wings: Option<Vec<IgnoredAny>>,
    #[serde(default)]
    rooms: Option<Vec<IgnoredAny>>,
    #[serde(default)]
    communities: Option<Vec<IgnoredAny>>,
    edges: Vec<Edge>,
    #[serde(rename = "structurePending", default)]
    structure_pending: Option<bool>,
    #[serde(rename = "generatedTs", default)]
    generated_ts: Option<String>,
}

#[derive(Deserialize)]
struct Node {
    #[serde(rename = "nounType", default)]
    noun_type: Option<i64>,
}

#[derive(Deserialize)]
struct Edge {
    #[serde(rename = "edgeType", default)]
    edge_type: Option<String>,
}

impl TopologySnapshotCounts {
    /// Count `data`, a stored snapshot's JSON. `None` when it does not decode (`nodes` or
    /// `edges` missing or not arrays, an `edgeType` that is not a string) or says
    /// `"structurePending": true`; a missing or null `structurePending` is not pending. A node with
    /// no `nounType` is not a drawer. `wings` and `rooms` count their entries. Edges count by `edgeType`: "tunnel", "kgFact", and
    /// "nmf_bond" as lattice; an edge with any other type, or none, is not counted.
    pub fn read(data: &[u8]) -> Option<Self> {
        let snapshot: Snapshot = serde_json::from_slice(data).ok()?;
        if snapshot.structure_pending == Some(true) {
            return None;
        }
        let mut edge_counts = TopologyEdgeCounts::default();
        for edge in &snapshot.edges {
            match edge.edge_type.as_deref() {
                Some("tunnel") => edge_counts.tunnel += 1,
                Some("kgFact") => edge_counts.kg_fact += 1,
                Some("nmf_bond") => edge_counts.lattice += 1,
                _ => {}
            }
        }
        Some(Self {
            drawer_count: snapshot.nodes.iter().filter(|n| n.noun_type == Some(0)).count(),
            wing_count: snapshot.wings.map_or(0, |w| w.len()),
            room_count: snapshot.rooms.map_or(0, |r| r.len()),
            community_count: snapshot.communities.map_or(0, |c| c.len()),
            edge_counts,
            generated_ts: snapshot.generated_ts,
        })
    }
}
