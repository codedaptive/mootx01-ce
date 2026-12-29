use std::collections::HashMap;

use cognition_kit::PreciseMatch;
use genius_locus_kit::coordinator::VerbDispatchError;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::{Filter, RecallFrame};

use super::fill_match_rooms_with;

/// Hydrates the match ids through `filter` as a structured frame, maps each
/// surviving drawer id to its parent node id, then runs
/// [`fill_match_rooms_with`] with
/// `EstateCoordinator::try_resolve_drawer_node_names`. With no matches it
/// reads nothing and returns `Ok`.
///
/// # Errors
/// The `VerbDispatchError` of the hydration read (`EstateNotOpen` for an
/// unknown handle, `EstateQuiesced` for a quiesced estate) or of the
/// node-name resolution (Swift `RoomNameResolution.resolve` throws the same
/// reads); `matches` keep their rooms when it fails.
pub(crate) fn fill_match_rooms(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    filter: &Filter,
    matches: &mut [PreciseMatch],
) -> Result<(), VerbDispatchError> {
    if matches.is_empty() {
        return Ok(());
    }
    let ids: Vec<String> = matches.iter().map(|matched| matched.id.clone()).collect();
    // The default Structured level loads `parent_node_id` without the body.
    let frame = RecallFrame::new(vec![filter.clone()]);
    let parents: HashMap<String, String> = coordinator
        .get_drawers_matching_frame(handle, &ids, &frame)?
        .into_iter()
        .map(|drawer| (drawer.id, drawer.parent_node_id))
        .collect();
    fill_match_rooms_with(matches, &parents, |ids| coordinator.try_resolve_drawer_node_names(handle, ids))
}
