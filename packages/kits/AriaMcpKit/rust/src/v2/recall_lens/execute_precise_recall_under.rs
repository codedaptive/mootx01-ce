//! `execute_precise_recall_under`: typed precise recall under an explicit
//! sensitivity ceiling.

use std::collections::BTreeMap;

use genius_locus_kit::EstateHandle;
use locus_kit::filter::Filter;
use serde_json::json;

use crate::v2::codec::V2InvalidArgument;

use super::{precise_filter::precise_filter, request_positive_integer::request_positive_integer, request_string::request_string};
use super::{
    v2_candidate_from_drawer, v2_row_span_text, V2PreciseRecallData, V2PreciseRecallFailure, V2RecallLensOperation,
    V2RecallLensRequest,
};

/// [`execute_precise_recall`](super::execute_precise_recall) with an explicit sensitivity ceiling: `Some`
/// ANDs `SensitivityAtMost` into the recall filter, so no row above it is
/// counted, ranked or returned.
pub fn execute_precise_recall_under(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
    maximum_sensitivity: Option<locus_kit::adjectives::AdjectiveSensitivity>,
) -> Result<V2PreciseRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallPrecise {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    let query = request_string(request, "query")?;
    let limit = request_positive_integer(request, "limit").unwrap_or(20);
    let pool = request_positive_integer(request, "pool")
        .unwrap_or(cognition_kit::PRECISE_DEFAULT_POOL)
        .min(500);
    let base_filter = precise_filter(request.optional_string("filter"))?;
    let filter = match request.optional_string("wing") {
        Some(wing) => Filter::All(vec![base_filter, Filter::InWing(wing.to_owned())]),
        None => base_filter,
    };
    let filter = match maximum_sensitivity {
        Some(ceiling) => Filter::All(vec![filter, Filter::SensitivityAtMost(ceiling)]),
        None => filter,
    };
    // The composition is an argument: it is checked before the first estate
    // read, so an unknown name is `invalid_argument` even on an estate whose
    // reads fail (Swift's order).
    let composition = request.optional_string("composition");
    if let Some(composition) = composition {
        if !neuron_kit::composition_grid::is_known(composition) {
            return Err(V2PreciseRecallFailure::Invalid(
                {
                    // Sorted names remain in the runner refusal message.
                    let mut names = neuron_kit::composition_grid::names();
                    names.sort_unstable();
                    V2InvalidArgument::new(
                        "$.composition",
                        format!("unknown composition '{}'; valid names: {}", super::super::codec::echo(composition), names.join(", ")),
                    )
                    .allowed(names)
                },
            ));
        }
    }
    let mut counted_frame = locus_kit::filter::RecallFrame::new(vec![filter.clone()]);
    counted_frame.hydration_level = locus_kit::filter::HydrationLevel::BitmapOnly;
    counted_frame.limit = Some(pool.max(limit));
    counted_frame.ordering = locus_kit::filter::Ordering::ByEventTimeDesc;
    super::super::report_withheld::recall(coordinator, handle, counted_frame, now_millis)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let all_drawers = coordinator
        .all_drawers(handle)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let parent_ids = all_drawers
        .iter()
        .map(|drawer| drawer.parent_node_id.clone())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let node_names = coordinator.try_resolve_drawer_node_names(handle, &parent_ids).map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let matches = crate::recipe_tools::execute_precise_recall_typed(
        coordinator,
        handle,
        query,
        filter,
        limit,
        pool,
        composition,
        now_millis,
        &node_names,
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;

    // Match the existing source-family containment gate before projection.
    let contents = matches
        .iter()
        .map(|matched| matched.content.as_str())
        .collect::<Vec<_>>();
    if neuron_kit::has_distinctive_tokens(query)
        && !neuron_kit::containment_satisfied(query, &contents)
    {
        return Ok(V2PreciseRecallData {
            results: Vec::new(),
            capabilities: None,
        });
    }

    let by_id = all_drawers
        .iter()
        .map(|drawer| (drawer.id.as_str(), drawer))
        .collect::<BTreeMap<_, _>>();
    let mut results = Vec::with_capacity(matches.len().min(50));
    for matched in matches.iter().take(50) {
        let drawer = by_id
            .get(matched.id.as_str())
            .ok_or(V2PreciseRecallFailure::Unavailable)?;
        let mut row = v2_candidate_from_drawer(drawer);
        row.span_text = v2_row_span_text(drawer, matched.span_hit.as_ref());
        row.score = Some(matched.score);
        row.room = Some(matched.room.clone());
        results.push(crate::result_composer::structured_row_object(&row));
    }
    let capabilities = match crate::recall_discrimination::classify(
        &matches
            .iter()
            .map(|matched| matched.score)
            .collect::<Vec<_>>(),
    ) {
        crate::recall_discrimination::DiscriminationLevel::Low => {
            Some(json!({"discrimination":"low"}))
        }
        crate::recall_discrimination::DiscriminationLevel::Medium => {
            Some(json!({"discrimination":"medium"}))
        }
        _ => None,
    };
    Ok(V2PreciseRecallData {
        results,
        capabilities,
    })
}
