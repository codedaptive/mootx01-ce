//! `execute_shaped_recall_typed`: the typed core of the named-shape recipe.
use cognition_kit::run_shaped_recall;
use locus_kit::filter::Filter;

/// Direct typed core for the named-shape recipe.  It takes the frontier
/// override and room-name map as typed arguments.
pub fn execute_shaped_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    query: &str,
    preset: &str,
    filter: Filter,
    limit: usize,
    now_millis: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
    frontier_k: Option<usize>,
) -> Result<cognition_kit::ShapedRecallOutput, cognition_kit::RecipeRunError> {
    run_shaped_recall(
        coordinator, handle, query, preset, filter, limit, now_millis, node_names, frontier_k,
    )
}
