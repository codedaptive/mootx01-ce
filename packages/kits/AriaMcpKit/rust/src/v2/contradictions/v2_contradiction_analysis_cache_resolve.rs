//! Resolving a proposal's selections against a retained analysis.

use std::collections::BTreeMap;

use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;
use super::v2_contradiction_candidate::V2ContradictionCandidate;
use super::v2_contradiction_proposal_refusal::V2ContradictionProposalRefusal;
use super::v2_contradiction_proposal_request::V2ContradictionProposalRequest;

impl V2ContradictionAnalysisCache {
    /// Resolve explicit selections without re-running analysis. The returned
    /// metadata is the input to the atomic LocusKit proposal operation.
    pub fn resolve_proposal(
        &mut self,
        request: &V2ContradictionProposalRequest,
        binding: &V2ContradictionAnalysisBinding,
        now_ms: i64,
    ) -> Result<Vec<V2ContradictionCandidate>, V2ContradictionProposalRefusal> {
        self.evict_expired(now_ms);
        let stored = self.analyses.get_mut(&request.analysis_ref).ok_or_else(|| {
            V2ContradictionProposalRefusal::expired()
        })?;
        if request.estate_id != Some(stored.binding.estate_id) && request.estate_id.is_some() {
            return Err(V2ContradictionProposalRefusal::estate_mismatch());
        }
        if stored.binding.authorization_context != binding.authorization_context {
            return Err(V2ContradictionProposalRefusal::context_mismatch());
        }
        if stored.binding.estate_id != binding.estate_id {
            return Err(V2ContradictionProposalRefusal::estate_mismatch());
        }
        if stored.binding.analysis_revision != binding.analysis_revision {
            return Err(V2ContradictionProposalRefusal::stale());
        }
        // LRU is accounting only. Expiry remains `created_at + TTL`.
        stored.last_accessed_at_ms = now_ms;
        let by_id: BTreeMap<&str, &V2ContradictionCandidate> = stored
            .candidates
            .iter()
            .map(|candidate| (candidate.candidate_id.as_str(), candidate))
            .collect();
        request
            .candidate_ids
            .iter()
            .map(|candidate_id| {
                by_id.get(candidate_id.as_str()).cloned().cloned().ok_or_else(|| {
                    V2ContradictionProposalRefusal::unknown_candidate(candidate_id)
                })
            })
            .collect()
    }
}
