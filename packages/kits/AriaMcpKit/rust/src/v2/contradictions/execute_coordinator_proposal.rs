use std::sync::{Arc, Mutex};

use super::replay_identity::replay_identity;
use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;
use super::v2_contradiction_proposal_refusal::V2ContradictionProposalRefusal;
use super::v2_contradiction_proposal_request::V2ContradictionProposalRequest;
use super::v2_contradiction_proposal_status::V2ContradictionProposalStatus;

pub fn execute_coordinator_proposal(
    coordinator: &Arc<Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    cache: &mut V2ContradictionAnalysisCache,
    request: &V2ContradictionProposalRequest,
    binding: &V2ContradictionAnalysisBinding,
    now_ms: i64,
) -> Result<Vec<V2ContradictionProposalStatus>, V2ContradictionProposalRefusal> {
    let candidates = cache.resolve_proposal(request, binding, now_ms)?;
    let selected = candidates.iter().map(|candidate| {
        let replay_identity = replay_identity(&request.analysis_ref, &candidate.candidate_id);
        // Reconstruct the hunt's canonical pair spelling: lowercase both ids,
        // sort them, and join them with a double bar.
        let mut pair = [candidate.source_memory_id.to_lowercase(), candidate.target_memory_id.to_lowercase()];
        pair.sort();
        genius_locus_kit::coordinator::SelectedConflictProposal {
            source_drawer_id: candidate.source_memory_id.clone(), target_drawer_id: candidate.target_memory_id.clone(),
            pair_key: format!("{}||{}", pair[0], pair[1]),
            tier: candidate.tier, renewal_identity: candidate.renewal_identity.clone(), label: candidate.renewal_identity.clone(),
            replay_identity, source_digest: candidate.source_digest.clone(), evidence_digest: candidate.evidence_digest.clone(),
        }
    }).collect::<Vec<_>>();
    use genius_locus_kit::coordinator::ConflictProposalBatchOutcome;
    use locus_kit::drawer_store::FiledConflictProposalOutcome;
    let outcome = coordinator.lock()
        .map_err(|_| V2ContradictionProposalRefusal::operation_failed("the estate coordinator lock is poisoned".to_owned()))?
        .file_selected_conflict_proposal_batch(handle, &selected, now_ms)
        .map_err(|error| V2ContradictionProposalRefusal::operation_failed(crate::interface_tools::describe_verb_dispatch_error(&error)))?;
    // The selection files all or nothing in one transaction: a stale candidate
    // refuses the whole request with `proposal_stale` and nothing is filed.
    match outcome {
        ConflictProposalBatchOutcome::Stale { .. } => Err(V2ContradictionProposalRefusal::stale()),
        ConflictProposalBatchOutcome::Filed(filed) => Ok(filed.into_iter().map(|outcome| match outcome {
            FiledConflictProposalOutcome::Created { tunnel_id, lifecycle } => V2ContradictionProposalStatus::Created { tunnel_id, lifecycle },
            FiledConflictProposalOutcome::Existing { tunnel_id, lifecycle } => V2ContradictionProposalStatus::Existing { tunnel_id, lifecycle },
            FiledConflictProposalOutcome::Settled => V2ContradictionProposalStatus::Settled,
        }).collect()),
    }
}
