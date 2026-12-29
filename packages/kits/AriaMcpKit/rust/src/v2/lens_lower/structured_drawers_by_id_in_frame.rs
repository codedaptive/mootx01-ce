//! Frame-preserving hydration of drawer ids through a projection.

use std::collections::BTreeMap;

use locus_kit::drawer::Drawer;
use locus_kit::filter::RecallFrame;

/// Variant of `structured_drawers_by_id` that preserves the caller's frame and
/// maps each admitted drawer through `project` (`drawer_fill`, or
/// `keystone_fill` for keystones). Partial-cue uses it after ranking so both
/// its recipe admission and its dense-row hydration apply the same authorized
/// predicate chain.
pub(super) fn structured_drawers_by_id_in_frame<T>(
    coord: &genius_locus_kit::coordinator::EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    ids: &[String],
    frame: &RecallFrame,
    project: fn(&Drawer) -> T,
) -> BTreeMap<String, T> {
    if ids.is_empty() {
        return BTreeMap::new();
    }
    match coord.estate_for(handle) {
        Ok(locus_estate) => {
            // `Full`: the fill carries the row's body (`raw_content`).
            let mut frame = frame.clone();
            frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
            locus_estate
                .get_drawers_matching_frame(ids, &frame)
                .map(|f| f.admissible.into_iter().map(|d| {
                    let fill = project(&d);
                    (d.id, fill)
                }).collect())
                .unwrap_or_default()
        }
        Err(_) => BTreeMap::new(),
    }
}
