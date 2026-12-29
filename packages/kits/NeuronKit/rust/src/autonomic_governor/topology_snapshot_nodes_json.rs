// autonomic_governor/topology_snapshot_nodes_json.rs
//
// The `topology_snapshot_nodes_json` function.

use std::collections::HashMap;

use locus_kit::drawer::Drawer;
use locus_kit::kg_fact::KGFact;

use crate::topology_analysis::GraphTopologyNode;
use crate::topology_projection::ProjectedNode;

use super::topology_containment::TopologyContainment;
use super::topology_fact_counts::topology_fact_counts;
use super::topology_snapshot_node_json::topology_snapshot_node_json;

/// The snapshot's node objects, one per topology node, each shaped by
/// `topology_snapshot_node_json` with its projection, its drawer row, its
/// placement in `containment`, and the count of `facts` whose source drawer id
/// matches its id, case-insensitively.
pub(super) fn topology_snapshot_nodes_json(
    nodes: &[GraphTopologyNode],
    projected: &HashMap<String, ProjectedNode>,
    drawers: &[Drawer],
    facts: &[KGFact],
    containment: &TopologyContainment,
) -> Vec<serde_json::Value> {
    let drawers_by_id: HashMap<&str, &Drawer> = drawers.iter().map(|d| (d.id.as_str(), d)).collect();
    let fact_counts = topology_fact_counts(drawers, facts);
    nodes.iter()
        .map(|n| topology_snapshot_node_json(
            n,
            projected.get(&n.id),
            drawers_by_id.get(n.id.as_str()).copied(),
            containment.placements.get(&n.id),
            fact_counts.get(&n.id).copied().unwrap_or(0),
        ))
        .collect()
}
