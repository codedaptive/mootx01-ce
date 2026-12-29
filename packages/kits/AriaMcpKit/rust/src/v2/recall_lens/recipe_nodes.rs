//! The wing and room names of the drawers' parent nodes, for a recipe's rows.
use std::collections::BTreeMap;

use genius_locus_kit::EstateHandle;

use super::V2PreciseRecallFailure;

pub(super) fn recipe_nodes(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    drawers: &BTreeMap<String, locus_kit::drawer::Drawer>,
) -> Result<std::collections::HashMap<String, (String, String)>, V2PreciseRecallFailure> {
    let parents = drawers
        .values()
        .map(|drawer| drawer.parent_node_id.clone())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    coordinator
        .try_resolve_drawer_node_names(handle, &parents)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)
}
