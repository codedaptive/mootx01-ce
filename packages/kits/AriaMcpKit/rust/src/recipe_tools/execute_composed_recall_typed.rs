//! `execute_composed_recall_typed`: the ComposedRecall recipe behind moot_recall_composed.

/// The ComposedRecall recipe behind moot_recall_composed: gather (recall
/// doors and tunnel chain walks), bound, sequence, select, and the picked
/// units' bodies within the per-unit budget. The request carries the decoded
/// configuration, the door's filter and the as-of instant.
pub fn execute_composed_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    request: &cognition_kit::composed_recall::ComposedRecallRequest,
    now_millis: i64,
) -> Result<cognition_kit::composed_recall::ComposedRecallResult, cognition_kit::RecipeRunError> {
    cognition_kit::composed_recall::run_composed_recall(coordinator, handle, request, now_millis)
}
