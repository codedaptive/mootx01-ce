//! `execute_temporal_recall_typed`: the typed core of temporal recall.
use locus_kit::filter::Filter;

/// Direct typed core for temporal recall.  The caller supplies the decoded
/// window/grab selectors so the recipe outcome retains its temporal evidence.
#[allow(clippy::too_many_arguments)]
pub fn execute_temporal_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    pool: usize,
    mode: cognition_kit::TemporalWindowMode,
    grab: cognition_kit::TemporalGrab,
    from: Option<&str>,
    to: Option<&str>,
    now_millis: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
) -> Result<cognition_kit::TemporalRecallOutcome, cognition_kit::RecipeRunError> {
    cognition_kit::run_temporal_recall(
        coordinator, handle, query, filter, limit, pool, mode, grab, from, to, now_millis,
        node_names,
    )
}
