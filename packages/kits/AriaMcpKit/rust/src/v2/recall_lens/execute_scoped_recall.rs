use std::collections::BTreeMap;

use genius_locus_kit::EstateHandle;

use crate::v2::codec::V2InvalidArgument;

use super::{admitted_display_rows::admitted_display_rows, recall_filter::recall_filter, recipe_query::recipe_query, recipe_row::recipe_row};
use super::{request_positive_integer::request_positive_integer, request_string::request_string};
use super::{scoped_filter, V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest, V2RecipeRecallData};

/// moot_recall_scoped — the ScopedRecall recipe over the selected v2 surface:
/// the cue's neighbourhood (corpus hits plus their tunnel far-ends) is the
/// scope, the query is searched inside it. Both stages run under the
/// caller's filter and wing; the withheld count is taken over the wing-scoped
/// frame the search stage runs under, as the sibling recall operations do.
pub fn execute_scoped_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallScoped {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    let filter = recall_filter(request)?;
    let limit = request_positive_integer(request, "limit").unwrap_or(20);
    // An empty cue names no neighbourhood; refuse it rather than answer with
    // the empty surface, the way an empty query is refused. It is checked
    // before the first estate read, so it is never flattened into
    // `Unavailable` (Swift's order).
    let cue = request_string(request, "cue")?;
    if cue.trim().is_empty() {
        return Err(V2PreciseRecallFailure::Invalid(
            V2InvalidArgument::new("$.cue", "Argument 'cue' must not be empty."),
        ));
    }
    let query = recipe_query(request)?;
    let scoped = scoped_filter(request)?;
    let mut counted_frame = locus_kit::filter::RecallFrame::new(vec![scoped]);
    counted_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    counted_frame.limit = Some(limit.max(20));
    crate::v2::report_withheld::recall(coordinator, handle, counted_frame, now_millis)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let matches = crate::recipe_tools::execute_scoped_recall_typed(
        coordinator,
        handle,
        cue,
        query,
        request.optional_string("wing").unwrap_or(""),
        filter.clone(),
        limit,
        now_millis,
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    // Rehydrate the emitted prefix through the caller's complete RecallFrame,
    // as connected recall does, so every gate applies before a body reaches
    // the public v2 shape; a failed rehydration read is `Unavailable`.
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
                Some(matched.score),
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
