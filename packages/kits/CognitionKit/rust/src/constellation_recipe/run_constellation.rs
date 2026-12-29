use std::collections::BTreeSet;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use neuron_kit::{constellations, Constellation};

use crate::error::{RecipeRunError, SubstrateError};

/// Cluster the drawer-to-drawer tunnel graph of `wing` into emergent
/// communities. Read-only; a recall failure propagates as
/// `RecipeRunError::Substrate`.
pub fn run_constellation(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    wing: &str,
    ts: f64,
) -> Result<Constellation, RecipeRunError> {
    let tunnels = coord
        .recall_tunnels(handle, wing)
        .map_err(|e| SubstrateError::new("recall_tunnels", format!("{e:?}")))?;

    let edges: Vec<(String, String)> = tunnels
        .iter()
        .filter_map(|t| match (&t.source_drawer_id, &t.target_drawer_id) {
            (Some(a), Some(b)) => Some((a.clone(), b.clone())),
            _ => None,
        })
        .collect();

    let mut node_set: BTreeSet<String> = BTreeSet::new();
    for (a, b) in &edges {
        node_set.insert(a.clone());
        node_set.insert(b.clone());
    }
    let nodes: Vec<String> = node_set.into_iter().collect();

    // The VizGraph telemetry row carries the caller's estate identifier and
    // timestamp. The tag is the uppercase hyphenated UUID, the text Swift's
    // `uuidString` produces, so both ports tag alike.
    let estate = uuid::Uuid::from_bytes(handle.estate_uuid)
        .to_string()
        .to_uppercase();
    Ok(constellations(
        &nodes,
        &edges,
        neuron_kit::constellation::DEFAULT_MAX_PASSES,
        &estate,
        ts,
    ))
}
