use std::collections::BTreeSet;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use neuron_kit::{keystones, Keystone};

use crate::error::{RecipeRunError, SubstrateError};

/// Rank the load-bearing memories in `wing` by eigenvalue centrality over its
/// drawer-to-drawer tunnel graph; return the top `top_k` keystones (descending
/// centrality, deterministic tie-break). A recall-tunnels failure propagates
/// as `RecipeRunError::Substrate`.
pub fn run_keystones(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    wing: &str,
    top_k: usize,
    ts: f64,
) -> Result<Vec<Keystone>, RecipeRunError> {
    let tunnels = coord
        .recall_tunnels(handle, wing)
        .map_err(|e| SubstrateError::new("recall_tunnels", format!("{e:?}")))?;

    // Edges: drawer-to-drawer tunnels only. Room and wing tunnels are not edges
    // between memories.
    let edges: Vec<(String, String)> = tunnels
        .iter()
        .filter_map(|t| match (&t.source_drawer_id, &t.target_drawer_id) {
            (Some(a), Some(b)) => Some((a.clone(), b.clone())),
            _ => None,
        })
        .collect();

    // Nodes: the union of edge endpoints. An isolated drawer has zero
    // centrality and is never load-bearing, so the edge set defines the graph.
    // Sorted (BTreeSet) for a deterministic node ordering.
    let mut node_set: BTreeSet<String> = BTreeSet::new();
    for (a, b) in &edges {
        node_set.insert(a.clone());
        node_set.insert(b.clone());
    }
    let nodes: Vec<String> = node_set.into_iter().collect();

    // The VizGraph telemetry row carries the estate identifier and the caller's
    // timestamp, not empty or zero defaults. The tag is the uppercase hyphenated
    // UUID, the text Swift's `uuidString` produces, so both ports tag alike.
    let estate = uuid::Uuid::from_bytes(handle.estate_uuid)
        .to_string()
        .to_uppercase();
    Ok(keystones(&nodes, &edges, top_k, &estate, ts))
}
