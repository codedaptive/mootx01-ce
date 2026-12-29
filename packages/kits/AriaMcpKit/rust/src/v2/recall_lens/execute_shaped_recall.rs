//! moot_recall_shaped over the selected v2 surface: presets, assisted presets
//! and lexicon expansion.
use genius_locus_kit::EstateHandle;

use crate::v2::codec::V2InvalidArgument;

use super::{recipe_drawers::recipe_drawers, recipe_nodes::recipe_nodes, recipe_query::recipe_query, recipe_row::recipe_row};
use super::request_positive_integer::request_positive_integer;
use super::{scoped_filter, V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest, V2RecallLensValue, V2RecipeRecallData};

pub fn execute_shaped_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallShaped {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    // Every argument is checked before the first estate read, so a bad one is
    // `invalid_argument` even on an estate whose reads fail (Swift's order:
    // the filter, then the preset and the scope it needs).
    let original_query = recipe_query(request)?;
    let filter = scoped_filter(request)?;
    let limit = request_positive_integer(request, "limit").unwrap_or(20);
    // frontier_k: thread candidate-pool depth override through to the engine when supplied.
    // Absent means the engine default formula; the engine clamps to [64, 256] regardless.
    let frontier_k = request_positive_integer(request, "frontier_k");
    let preset = request.optional_string("preset").unwrap_or("balanced");
    if !genius_locus_kit::recall::RecallShape::PRESET_NAMES.contains(&preset)
        && !cognition_kit::shaped_recall::ASSISTED_PRESET_NAMES.contains(&preset) {
        // Closed-set runner refusals name the sorted presets in their text.
        let mut names: Vec<&str> = genius_locus_kit::recall::RecallShape::PRESET_NAMES
            .iter().chain(cognition_kit::shaped_recall::ASSISTED_PRESET_NAMES.iter()).copied().collect();
        names.sort_unstable();
        names.dedup();
        return Err(V2PreciseRecallFailure::Invalid(
            V2InvalidArgument::new("$.preset", format!("unknown preset '{}'; valid presets: {}", crate::v2::codec::echo(preset), names.join(", ")))
                .allowed(names.iter().map(|name| (*name).to_owned())),
        ));
    }
    let assisted_scope = if cognition_kit::shaped_recall::ASSISTED_PRESET_NAMES.contains(&preset) {
        use genius_locus_kit::signal_read::SignalScope;
        Some(match preset {
            "topic_routed" => match request.values.get("room_id") {
                Some(V2RecallLensValue::Uuid(id)) => SignalScope::Room(id.to_string()),
                _ => return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new("$.room_id", "topic_routed requires a room UUID."))),
            },
            "lexicon_expanded" => match request.values.get("wing_id") {
                Some(V2RecallLensValue::Uuid(id)) => SignalScope::Wing(id.to_string()),
                _ => return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new("$.wing_id", "lexicon_expanded requires a wing UUID."))),
            },
            _ => SignalScope::Estate,
        })
    } else {
        None
    };
    let expansion_wing_id = if assisted_scope.is_none() && request.optional_string("expand") == Some("lexicon") {
        match request.values.get("wing_id") {
            Some(V2RecallLensValue::Uuid(id)) => Some(id.to_string()),
            // Unreachable through decode, which requires wing_id with expand;
            // worded as the decode check is.
            _ => return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new("$.wing_id", "Lexicon expansion requires a wing UUID."))),
        }
    } else {
        None
    };
    let drawers = recipe_drawers(coordinator, handle)?;
    let mut counted_frame = locus_kit::filter::RecallFrame::new(vec![filter.clone()]);
    counted_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    counted_frame.limit = Some(limit);
    counted_frame.ordering = locus_kit::filter::Ordering::ByEventTimeDesc;
    crate::v2::report_withheld::recall(coordinator, handle, counted_frame, now_millis)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let nodes = recipe_nodes(coordinator, handle, &drawers)?;
    if let Some(scope) = assisted_scope {
        let (output, receipt) = cognition_kit::shaped_recall::run_assisted(coordinator, handle,
            original_query, preset, scope, filter,
            limit, now_millis, &nodes,
            frontier_k).map_err(|_| V2PreciseRecallFailure::Unavailable)?;
        let results = output.matches.iter().filter_map(|matched| drawers.get(&matched.id).map(|drawer|
            recipe_row(drawer, Some(matched.room.clone()), Some(matched.score), None, matched.span_hit.as_ref()))).collect();
        return Ok(V2RecipeRecallData { results, metadata: Some(serde_json::json!({"routing": receipt})) });
    }
    let expanded_query = match expansion_wing_id {
        Some(wing_id) => coordinator.expand_wing_lexicon_query(handle, original_query, &wing_id, 8, 256)
            .map_err(|_| V2PreciseRecallFailure::Unavailable)?.text,
        None => original_query.to_string(),
    };
    let output = crate::recipe_tools::execute_shaped_recall_typed(
        coordinator,
        handle,
        &expanded_query,
        preset,
        filter,
        limit,
        now_millis,
        &nodes,
        frontier_k,
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let results = output
        .matches
        .iter()
        .filter_map(|matched| {
            drawers.get(&matched.id).map(|drawer| {
                recipe_row(
                    drawer,
                    Some(matched.room.clone()),
                    Some(matched.score),
                    None,
                    matched.span_hit.as_ref(),
                )
            })
        })
        .collect();
    Ok(V2RecipeRecallData {
        results,
        metadata: None,
    })
}
