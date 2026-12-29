// topology_edge_counts.rs — TopologyEdgeCounts: a topology snapshot's edges counted by kind,
// as `GET /api/topology/estates` serves them in `edgeCounts`.

use serde::Serialize;

/// Edge counts by kind. `lattice` counts the snapshot's `nmf_bond` edges.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TopologyEdgeCounts {
    pub tunnel: usize,
    #[serde(rename = "kgFact")]
    pub kg_fact: usize,
    pub lattice: usize,
}
