//! moot_recall_vague over the selected v2 surface: summary hits, then their originals.
use genius_locus_kit::EstateHandle;
use serde_json::json;

use super::{recipe_query::recipe_query, recipe_row::recipe_row, request_positive_integer::request_positive_integer};
use super::{V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest, V2RecipeRecallData};

pub fn execute_vague_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
) -> Result<V2RecipeRecallData, V2PreciseRecallFailure> {
    if request.operation != V2RecallLensOperation::RecallVague {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    let limit = request_positive_integer(request, "limit")
        .unwrap_or(20)
        .min(50);
    let output = crate::recipe_tools::execute_vague_recall_typed(
        coordinator,
        handle,
        recipe_query(request)?,
        limit,
        limit,
        limit,
    )
    .map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    crate::v2::report_withheld::record(output.withheld_by_sensitivity);
    let results = output
        .vague_hits
        .iter()
        .map(|drawer| {
            let mut row = recipe_row(drawer, None, None, None, None);
            row.as_object_mut()
                .expect("fixed recall row")
                .insert("tier".to_owned(), json!("summary"));
            row
        })
        .chain(output.constituents.iter().map(|drawer| {
            let mut row = recipe_row(drawer, None, None, None, None);
            row.as_object_mut()
                .expect("fixed recall row")
                .insert("tier".to_owned(), json!("original"));
            row
        }))
        .collect();
    Ok(V2RecipeRecallData {
        results,
        metadata: None,
    })
}
