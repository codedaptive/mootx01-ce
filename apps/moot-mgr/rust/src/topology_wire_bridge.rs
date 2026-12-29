// topology_wire_bridge.rs — TopologyWireBridge: the live tunnels or kgFact edges between two
// wings (or two rooms of one wing) of the `/api/graph` v4 levels. Twin of Swift
// TopologyWireBridge.

use serde::Serialize;

/// One (unordered container pair, edge type) row; `source < target` by byte order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyWireBridge {
    pub source: String,
    pub target: String,
    /// "tunnel" or "kgFact".
    pub edge_type: String,
    pub edge_count: usize,
}
