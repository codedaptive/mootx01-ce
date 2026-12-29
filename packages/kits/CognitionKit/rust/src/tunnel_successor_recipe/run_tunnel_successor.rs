use std::collections::BTreeMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use crate::error::{RecipeRunError, SubstrateError};

use super::Successor;

/// Predict the memories most likely to follow `anchor_id` in `wing`: rank the
/// targets of its outgoing drawer-to-drawer tunnels by frequency, top `k`
/// (ties broken by id). Read-only; recall failure → `RecipeRunError::Substrate`.
pub fn run_tunnel_successor(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    wing: &str,
    anchor_id: &str,
    k: usize,
) -> Result<Vec<Successor>, RecipeRunError> {
    let tunnels = coord
        .recall_tunnels(handle, wing)
        .map_err(|e| SubstrateError::new("recall_tunnels", format!("{e:?}")))?;

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for t in &tunnels {
        if t.source_drawer_id.as_deref() == Some(anchor_id) {
            if let Some(target) = &t.target_drawer_id {
                if target != anchor_id {
                    *counts.entry(target.clone()).or_insert(0) += 1;
                }
            }
        }
    }

    let mut ranked: Vec<Successor> = counts
        .into_iter()
        .map(|(id, weight)| Successor { id, weight })
        .collect();
    ranked.sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| a.id.cmp(&b.id)));
    ranked.truncate(k);
    Ok(ranked)
}
