// constellation/constellations.rs
//
// The `constellations` function.

use std::collections::BTreeMap;
use substrate_ml::community_detection::CommunityDetection;
use crate::structure_graph;

use super::Constellation;

/// Detect communities over the undirected, unit-weight graph formed by `edges`,
/// grouping `node_ids` by community. Self-loops and absent-endpoint edges are
/// ignored. Empty `node_ids` ⇒ no communities (C-16).
///
/// `estate` and `ts` thread into SubstrateML so VizGraph telemetry rows carry
/// the correct estate tag and timestamp. Never supply a live clock here —
/// callers must inject the timestamp.
pub fn constellations(
    node_ids: &[String],
    edges: &[(String, String)],
    max_passes: usize,
    estate: &str,
    ts: f64,
) -> Constellation {
    if node_ids.is_empty() {
        return Constellation {
            communities: Vec::new(),
        };
    }

    let adjacency = structure_graph::build(node_ids, edges);
    // Full Louvain at the shared lens resolution (see
    // topology_analysis::TOPOLOGY_RESOLUTION for the derivation):
    // SPEC § 7.3's auto-rooming consumer is this lens, and phase-1-only
    // results fragment pair-bonded clusters.
    // estate and ts tag the VizGraph telemetry row.
    let labels = CommunityDetection::detect_full(
        &adjacency,
        crate::topology_analysis::TOPOLOGY_MAX_LEVELS,
        max_passes,
        crate::topology_analysis::TOPOLOGY_RESOLUTION,
        estate,
        ts,
    );

    // Group ids by their assigned label, then impose an id-derived canonical
    // ordering so the result is independent of the label integers.
    let mut by_label: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (i, &label) in labels.iter().enumerate() {
        by_label.entry(label).or_default().push(node_ids[i].clone());
    }
    let mut communities: Vec<Vec<String>> = by_label
        .into_values()
        .map(|mut group| {
            group.sort();
            group
        })
        .collect();
    communities.sort_by(|a, b| a[0].cmp(&b[0]));

    Constellation { communities }
}
