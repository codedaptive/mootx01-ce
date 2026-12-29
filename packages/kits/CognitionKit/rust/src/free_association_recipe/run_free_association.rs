use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::id_binding::id_key;
use neuron_kit::spreading_activation;

use crate::error::{RecipeRunError, SubstrateError};

use super::Association;

/// Teleport-home probability for the restart walk. Matches GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4
/// default (`RandomWalks::DEFAULT_RESTART_PROB`).
const RESTART_PROB: f64 = 0.15;

/// Free-associate from `seed_drawer_id` over `wing`'s tunnel graph: walk
/// `walk_length` steps with restart and return the top `k` most-activated
/// drawers. The seed and the tunnel endpoints are matched up to letter case;
/// the walk's random seed is the seed text as given. A seed absent from the
/// graph (no tunnel touches it) yields no associations. Read-only; a recall
/// failure propagates as `RecipeRunError::Substrate`.
pub fn run_free_association(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    wing: &str,
    seed_drawer_id: &str,
    walk_length: usize,
    k: usize,
) -> Result<Vec<Association>, RecipeRunError> {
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

    // Sorted node set gives deterministic index assignment. A node is a drawer
    // id up to letter case (`id_key`), because tunnels can hold either case and
    // ARIA passes the seed lowercase (LOCUSKIT_SPEC § ID binding). Each node
    // reports its smallest stored spelling. For ids in one spelling, key order
    // is text order.
    let mut stored: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for (a, b) in &edges {
        for id in [a, b] {
            let key = id_key(id);
            match stored.get(&key) {
                Some(held) if held <= id => {}
                _ => {
                    stored.insert(key, id.clone());
                }
            }
        }
    }
    let nodes: Vec<String> = stored.keys().cloned().collect();
    let seed_idx = match nodes.iter().position(|n| *n == id_key(seed_drawer_id)) {
        Some(i) => i,
        None => return Ok(Vec::new()), // seed not in the graph: no associations
    };

    // Directed weighted adjacency; each tunnel is one unit-weight out-edge.
    let mut index = std::collections::BTreeMap::new();
    for (i, n) in nodes.iter().enumerate() {
        index.insert(n.clone(), i);
    }
    let mut adjacency: Vec<Vec<(usize, f64)>> = vec![Vec::new(); nodes.len()];
    for (a, b) in &edges {
        let (ai, bi) = (index[&id_key(a)], index[&id_key(b)]);
        adjacency[ai].push((bi, 1.0));
    }

    // Deterministic walk seed from the seed drawer id (no clock).
    let rng_seed = substrate_types::fnv::hash64(seed_drawer_id);
    let activated =
        spreading_activation(&adjacency, seed_idx, walk_length, RESTART_PROB, rng_seed, k);

    Ok(activated
        .into_iter()
        .map(|a| Association {
            drawer_id: stored[&nodes[a.node]].clone(),
            activation: a.activation,
        })
        .collect())
}
