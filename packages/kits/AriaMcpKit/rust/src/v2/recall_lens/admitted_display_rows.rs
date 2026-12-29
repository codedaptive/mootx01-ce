use genius_locus_kit::EstateHandle;
use locus_kit::filter::Filter;

use super::V2PreciseRecallFailure;

/// Rehydrates a recipe's emitted ids through the caller's full-hydration
/// `RecallFrame` and returns the admitted drawers. Either estate read failing
/// is `Unavailable`: the display rows are never silently empty.
pub(super) fn admitted_display_rows(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    filter: Filter,
    match_ids: &[String],
) -> Result<Vec<locus_kit::drawer::Drawer>, V2PreciseRecallFailure> {
    let estate = coordinator
        .estate_for(handle)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let mut frame = locus_kit::filter::RecallFrame::new(vec![filter]);
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    estate
        .get_drawers_matching_frame(match_ids, &frame)
        .map(|found| found.admissible)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)
}
