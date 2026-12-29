//! `execute_connected_recall_typed`: the typed core of the graph-diffusion connected-recall recipe.
use locus_kit::filter::Filter;

/// Direct typed core for the graph-diffusion connected-recall recipe.
pub fn execute_connected_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    query: &str,
    wing: &str,
    filter: Filter,
    limit: usize,
    steps: usize,
    now_millis: i64,
) -> Result<Vec<cognition_kit::connected_recall::ConnectedMatch>, cognition_kit::RecipeRunError> {
    cognition_kit::connected_recall::run_connected_recall(
        coordinator, handle, query, wing, filter, limit, steps, now_millis,
    )
}
