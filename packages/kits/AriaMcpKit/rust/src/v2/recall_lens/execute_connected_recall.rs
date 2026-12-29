//! moot_recall_connected over the selected v2 surface.
use std::collections::BTreeMap;

use genius_locus_kit::EstateHandle;

use super::{admitted_display_rows::admitted_display_rows, recall_filter::recall_filter, recipe_query::recipe_query, recipe_row::recipe_row};
use super::request_positive_integer::request_positive_integer;
use super::{scoped_filter, V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest, V2RecipeRecallData};

pub fn execute_connected_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallConnected {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    // `wing` controls only the tunnel side of ConnectedRecall.  The anchor
    // search remains caller-filtered but estate-wide.
    // Folding wing into this filter would make an otherwise
    // eligible anchor invisible before the graph walk starts. The withheld
    // count is taken over the wing-scoped frame, so both ports report the
    // same number.
    // Every argument is checked before the first estate read (Swift's order).
    let filter = recall_filter(request)?;
    let scoped = scoped_filter(request)?;
    let query = recipe_query(request)?;
    let mut counted_frame = locus_kit::filter::RecallFrame::new(vec![scoped]);
    counted_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    counted_frame.limit = Some(request_positive_integer(request, "limit").unwrap_or(20).max(20));
    crate::v2::report_withheld::recall(coordinator, handle, counted_frame, now_millis)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let matches = crate::recipe_tools::execute_connected_recall_typed(
        coordinator,
        handle,
        query,
        request.optional_string("wing").unwrap_or(""),
        filter.clone(),
        request_positive_integer(request, "limit").unwrap_or(20),
        // `depth` is the walk length per anchor (steps); omitted means the
        // recipe default. The recipe clamps to its ceiling.
        request_positive_integer(request, "depth")
            .unwrap_or(cognition_kit::connected_recall::CONNECTED_DEFAULT_STEPS),
        now_millis,
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;

    // Connected matches can include graph-walk endpoints.  Rehydrate the
    // emitted prefix through the caller's complete RecallFrame rather than
    // consulting all_drawers: this applies tombstone, sensitivity, and every
    // explicit caller gate before any row body reaches the public v2 shape.
    // The selected v2 surface projects only admitted rows. A failed
    // rehydration read is `Unavailable`, never an empty success (Swift
    // `RecipeTools.structuredDrawersByID` throws).
    let shown = &matches[..matches.len().min(50)];
    let match_ids: Vec<String> = shown.iter().map(|matched| matched.id.clone()).collect();
    let admitted = admitted_display_rows(coordinator, handle, filter, &match_ids)?;
    let by_id: BTreeMap<&str, &locus_kit::drawer::Drawer> =
        admitted.iter().map(|drawer| (drawer.id.as_str(), drawer)).collect();
    let results = shown
        .iter()
        .filter_map(|matched| {
            by_id.get(matched.id.as_str()).map(|drawer| recipe_row(
                drawer,
                Some(matched.room.clone()),
                None,
                Some(matched.source.clone()),
                matched.span_hit.as_ref(),
            ))
        })
        .collect();
    Ok(V2RecipeRecallData {
        results,
        metadata: None,
    })
}
