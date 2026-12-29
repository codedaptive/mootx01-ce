//! `execute_walk_recall_typed`: the typed core of the walk ladder.
use locus_kit::filter::Filter;

/// Direct typed core for the walk ladder.  Its result preserves both the
/// winning rows and stage evidence; renderers do not reconstruct it from text.
pub fn execute_walk_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    now_millis: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<cognition_kit::WalkRecallOutcome, cognition_kit::RecipeRunError> {
    cognition_kit::run_walk_recall(
        coordinator, handle, query, filter, limit, now_millis, node_names,
    )
}
