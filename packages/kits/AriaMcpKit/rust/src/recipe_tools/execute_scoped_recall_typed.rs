//! `execute_scoped_recall_typed`: the ScopedRecall recipe behind moot_recall_scoped.
use locus_kit::filter::Filter;

/// The ScopedRecall recipe behind moot_recall_scoped: cue → scope (corpus
/// hits, seed-fact sources, fact-matched memories and tunnel far-ends) →
/// query searched inside the scope, at the recipe's default seed sizes.
#[allow(clippy::too_many_arguments)]
pub fn execute_scoped_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    cue: &str,
    query: &str,
    wing: &str,
    filter: Filter,
    limit: usize,
    now_millis: i64,
) -> Result<Vec<cognition_kit::scoped_recall::ScopedMatch>, cognition_kit::RecipeRunError> {
    cognition_kit::scoped_recall::run_scoped_recall(
        coordinator, handle, cue, query, wing, filter, limit,
        cognition_kit::scoped_recall::SCOPED_DEFAULT_SCOPE_HITS,
        cognition_kit::scoped_recall::SCOPED_DEFAULT_SEED_FACTS,
        cognition_kit::scoped_recall::SCOPED_DEFAULT_FACT_MATCHES,
        now_millis,
    )
}
