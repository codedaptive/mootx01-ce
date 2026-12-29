//! Every drawer of the estate, keyed by id, for a recipe's row projection.
use std::collections::BTreeMap;

use genius_locus_kit::EstateHandle;

use super::V2PreciseRecallFailure;

pub(super) fn recipe_drawers(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
) -> Result<BTreeMap<String, locus_kit::drawer::Drawer>, V2PreciseRecallFailure> {
    coordinator
        .all_drawers(handle)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)
        .map(|drawers| {
            drawers
                .into_iter()
                .map(|drawer| (drawer.id.clone(), drawer))
                .collect()
        })
}
