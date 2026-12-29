// topology_container_tallies.rs — TopologyContainerTallies: what one wing or room of the
// `/api/graph` v4 levels counts from its placed drawers and the live edges that touch them.
// Twin of Swift TopologyContainerTallies.

use std::collections::HashMap;

use crate::topology_level_snapshot::TopologyLevelSnapshot;

/// The edge counts and activity span of one container.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TopologyContainerTallies {
    /// Live tunnels with at least one endpoint in the container; one with both ends inside
    /// counts once.
    pub tunnel_count: usize,
    /// Live kgFact edges, counted as tunnels are.
    pub kg_fact_count: usize,
    /// The least `createdTs` of the container's drawers, by byte order of the text.
    pub created_ts: Option<String>,
    /// The greatest `lastActiveTs` of the container's drawers.
    pub last_active_ts: Option<String>,
}

impl TopologyContainerTallies {
    /// The tallies of every container `container_of` places a drawer in, keyed by container
    /// id. `container_of` maps a drawer id to its container, or `None` when unplaced.
    pub fn by_container<'a>(
        snapshot: &'a TopologyLevelSnapshot,
        container_of: impl Fn(&str) -> Option<&'a str>,
    ) -> HashMap<&'a str, Self> {
        let mut tallies: HashMap<&str, Self> = HashMap::new();
        for node in &snapshot.nodes {
            let Some(container) = container_of(&node.id) else { continue };
            let tally = tallies.entry(container).or_default();
            if let Some(ts) = &node.created_ts {
                if tally.created_ts.as_ref().map_or(true, |least| ts < least) {
                    tally.created_ts = Some(ts.clone());
                }
            }
            if let Some(ts) = &node.last_active_ts {
                if tally.last_active_ts.as_ref().map_or(true, |greatest| ts > greatest) {
                    tally.last_active_ts = Some(ts.clone());
                }
            }
        }
        for edge in snapshot.live_edges() {
            let source = container_of(&edge.source);
            let target = container_of(&edge.target).filter(|target| Some(*target) != source);
            for container in [source, target].into_iter().flatten() {
                let tally = tallies.entry(container).or_default();
                match edge.edge_type.as_str() {
                    "tunnel" => tally.tunnel_count += 1,
                    "kgFact" => tally.kg_fact_count += 1,
                    _ => {}
                }
            }
        }
        tallies
    }
}
