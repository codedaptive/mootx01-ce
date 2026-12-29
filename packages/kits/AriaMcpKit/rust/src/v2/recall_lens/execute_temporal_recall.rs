//! moot_recall_temporal over the selected v2 surface.
use genius_locus_kit::EstateHandle;
use serde_json::json;

use crate::v2::codec::V2InvalidArgument;

use super::{recipe_drawers::recipe_drawers, recipe_nodes::recipe_nodes, recipe_query::recipe_query, recipe_row::recipe_row};
use super::request_positive_integer::request_positive_integer;
use super::{scoped_filter, V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest, V2RecipeRecallData};

pub fn execute_temporal_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallTemporal {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    // Decode has validated and normalized these before estate admission.
    let from = request.optional_string("from");
    let to = request.optional_string("to");
    // Every argument is checked before the first estate read, so a bad one is
    // `invalid_argument` even on an estate whose reads fail (Swift's order:
    // the filter, then the window and grab).
    let query = recipe_query(request)?;
    let filter = scoped_filter(request)?;
    // An unknown window or grab is answered with one refusal at `window`.
    let unknown_selector = || V2PreciseRecallFailure::Invalid(
        V2InvalidArgument::new("$.window", "Unknown temporal window or grab selector."));
    let mode = cognition_kit::TemporalWindowMode::parse(request.optional_string("window"))
        .map_err(|_| unknown_selector())?;
    let grab = cognition_kit::TemporalGrab::parse(request.optional_string("grab"))
        .map_err(|_| unknown_selector())?;
    let drawers = recipe_drawers(coordinator, handle)?;
    let nodes = recipe_nodes(coordinator, handle, &drawers)?;
    let output = crate::recipe_tools::execute_temporal_recall_typed(
        coordinator,
        handle,
        query,
        filter,
        request_positive_integer(request, "limit").unwrap_or(20),
        request_positive_integer(request, "pool")
            .unwrap_or(cognition_kit::TEMPORAL_DEFAULT_POOL)
            .min(500),
        mode,
        grab,
        from.as_deref(),
        to.as_deref(),
        now_millis,
        &nodes,
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let results = output
        .matches
        .iter()
        .filter_map(|matched| {
            drawers.get(&matched.id).map(|drawer| {
                let mut row = recipe_row(drawer, Some(matched.room.clone()), None, None, matched.span_hit.as_ref());
                if let Some(event_time) = &matched.event_time {
                    row.as_object_mut()
                        .expect("fixed recall row")
                        .insert("eventTime".to_owned(), json!(event_time));
                }
                row
            })
        })
        .collect();
    let metadata = output.windows.first().map(|window| {
        let mut temporal = serde_json::Map::from_iter([
            ("mode".to_owned(), json!(output.mode.as_str())),
            ("source".to_owned(), json!(output.window_source)),
            ("grab".to_owned(), json!(output.grab.as_str())),
            ("from".to_owned(), json!(window.start)),
            ("to".to_owned(), json!(window.end)),
        ]);
        if output.applied_pad != 0 {
            temporal.insert("widenedDays".to_owned(), json!(output.applied_pad));
        }
        json!({"temporal": temporal})
    });
    Ok(V2RecipeRecallData { results, metadata })
}
