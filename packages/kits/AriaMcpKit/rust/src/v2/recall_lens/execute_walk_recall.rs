//! moot_recall_walk over the selected v2 surface, with the stage that answered.
use genius_locus_kit::EstateHandle;
use serde_json::json;

use super::{recipe_drawers::recipe_drawers, recipe_nodes::recipe_nodes, recipe_query::recipe_query, recipe_row::recipe_row};
use super::request_positive_integer::request_positive_integer;
use super::{scoped_filter, V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest, V2RecipeRecallData};

pub fn execute_walk_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallWalk {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    // The arguments are checked before the first estate read (Swift's order).
    let query = recipe_query(request)?;
    let filter = scoped_filter(request)?;
    let drawers = recipe_drawers(coordinator, handle)?;
    let nodes = recipe_nodes(coordinator, handle, &drawers)?;
    let output = crate::recipe_tools::execute_walk_recall_typed(
        coordinator,
        handle,
        query,
        filter,
        request_positive_integer(request, "limit").unwrap_or(20),
        now_millis,
        &nodes,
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
    let stage = match output.stage {
        cognition_kit::WalkStage::Stage1SessionHybrid => "stage1_session_hybrid",
        cognition_kit::WalkStage::Stage2PreciseHamming => "stage2_precise_hamming",
    };
    Ok(V2RecipeRecallData {
        results,
        metadata: Some(json!({"walk": {"stage": stage, "stoppedEarly": output.stopped_early}})),
    })
}
