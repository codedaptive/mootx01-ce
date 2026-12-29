//! `execute_precise_recall_typed`: the typed core of the PreciseRecall recipe.
use cognition_kit::run_precise_recall;
use locus_kit::filter::Filter;

/// Direct typed core for the PreciseRecall recipe.
///
/// Returns CognitionKit matches rather than a rendered ARIA result, so the
/// selected surface retains rank, room, body, and precision evidence directly.
pub fn execute_precise_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    pool: usize,
    composition: Option<&str>,
    now_millis: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<Vec<cognition_kit::PreciseMatch>, cognition_kit::RecipeRunError> {
    run_precise_recall(
        coordinator, handle, query, filter, limit, pool, composition, now_millis, node_names,
    )
}
