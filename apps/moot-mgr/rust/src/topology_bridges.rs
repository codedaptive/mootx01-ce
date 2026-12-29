// topology_bridges.rs — topology_bridges: the wing bridges or room bridges of the
// `/api/graph` v4 levels. Twin of Swift TopologyBridges.

use std::collections::BTreeMap;

use crate::topology_level_snapshot::TopologyLevelSnapshot;
use crate::topology_wire_bridge::TopologyWireBridge;

/// Count the live tunnel and kgFact edges of `snapshot` whose endpoints `container_of` puts
/// in two different containers, one row per (unordered pair, edge type), with
/// `source < target`. An edge with an endpoint `container_of` does not place is not counted.
/// Ordered by edge count descending, then source, target and edge type ascending.
pub fn topology_bridges<'a>(
    snapshot: &'a TopologyLevelSnapshot,
    container_of: impl Fn(&str) -> Option<&'a str>,
) -> Vec<TopologyWireBridge> {
    let mut counts: BTreeMap<(&str, &str, &str), usize> = BTreeMap::new();
    for edge in snapshot.live_edges().filter(|edge| edge.is_tunnel_or_kg_fact()) {
        let (Some(source), Some(target)) = (container_of(&edge.source), container_of(&edge.target)) else {
            continue;
        };
        if source == target {
            continue;
        }
        let pair = if source < target { (source, target) } else { (target, source) };
        *counts.entry((pair.0, pair.1, edge.edge_type.as_str())).or_insert(0) += 1;
    }
    let mut bridges: Vec<TopologyWireBridge> = counts
        .into_iter()
        .map(|((source, target, edge_type), edge_count)| TopologyWireBridge {
            source: source.to_string(),
            target: target.to_string(),
            edge_type: edge_type.to_string(),
            edge_count,
        })
        .collect();
    bridges.sort_by(|a, b| b.edge_count.cmp(&a.edge_count));
    bridges
}
