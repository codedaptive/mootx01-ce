//! `execute_vague_recall_typed`: the typed core of the two-hop vague-recall seam.

/// Direct typed core for the two-hop vague-recall seam.  The estate call is
/// made here; presentation is left to the caller.
pub fn execute_vague_recall_typed(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    query: &str,
    hit_limit: usize,
    constituents_per_hit: usize,
    total_constituents: usize,
) -> Result<genius_locus_kit::brain::consolidation_cycle::VagueRecallResult, genius_locus_kit::VerbDispatchError> {
    coordinator.vague_recall(handle, query, hit_limit, constituents_per_hit, total_constituents)
}
