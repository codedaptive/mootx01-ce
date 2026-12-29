use std::sync::{Arc, Mutex};

use uuid::Uuid;

use super::candidate_evidence_from_drawers::candidate_evidence_from_drawers;
use super::v2_contradiction_candidate::V2ContradictionCandidate;
use super::v2_contradiction_candidate_evidence::V2ContradictionCandidateEvidence;

/// Re-read only the selected endpoints through the default current,
/// trustworthy, elevated-sensitivity frame before rendering them. Bodies are
/// capped for this response and are never copied into the retained analysis.
pub fn coordinator_candidate_evidence(
    coordinator: &Arc<Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    candidates: &[V2ContradictionCandidate],
) -> Result<Vec<V2ContradictionCandidateEvidence>, String> {
    use locus_kit::{
        adjectives::AdjectiveSensitivity,
        filter::{Filter, HydrationLevel, RecallFrame},
    };

    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    // Every storage spelling of each endpoint id
    // (`locus_kit::id_binding::id_spellings`), so a drawer either port filed
    // is hydrated.
    let mut ids = Vec::with_capacity(candidates.len() * 4);
    for candidate in candidates {
        for raw in [&candidate.source_memory_id, &candidate.target_memory_id] {
            let id = Uuid::parse_str(raw)
                .map_err(|_| "selected contradiction evidence is unavailable".to_owned())?;
            ids.extend(locus_kit::id_binding::id_spellings(&id));
        }
    }
    ids.sort();
    ids.dedup();
    let mut frame = RecallFrame::new(vec![
        Filter::CurrentlyBelieve,
        Filter::Trustworthy,
        Filter::SensitivityAtMost(AdjectiveSensitivity::Elevated),
    ]);
    frame.hydration_level = HydrationLevel::Full;
    let coordinator = coordinator.lock().map_err(|_| "estate coordinator lock poisoned".to_owned())?;
    let drawers = coordinator
        .get_drawers_matching_frame(handle, &ids, &frame)
        .map_err(|error| format!("contradiction evidence hydration failed: {error:?}"))?;
    candidate_evidence_from_drawers(candidates, &drawers)
}
