// codechi:test zit
use aria_mcp::v2::contradictions::{
    execute_hunt, V2ReadOnlyContradictionHuntSource, V2ContradictionAnalysisBinding,
    V2ContradictionAnalysisCache, V2ContradictionCacheError, V2ContradictionFinding,
    V2ContradictionProposalRequest, ANALYSIS_REFERENCE_TTL_MS, MAX_CANDIDATES_PER_ANALYSIS,
    MAX_LIVE_ANALYSES_PER_CONTEXT,
};
use std::cell::Cell;

use super::contradictions_support::{binding, finding};

#[test]
fn candidate_limit_is_a_hard_error() {
    let mut cache = V2ContradictionAnalysisCache::new();
    let findings = std::iter::repeat_with(finding)
        .take(MAX_CANDIDATES_PER_ANALYSIS + 1)
        .collect();
    let ids = (0..=MAX_CANDIDATES_PER_ANALYSIS)
        .map(|index| format!("candidate-{index}"))
        .collect();
    assert_eq!(
        cache.store_hunt("analysis".to_owned(), ids, binding(), findings, 10),
        Err(V2ContradictionCacheError::CandidateLimitExceeded)
    );
}

#[test]
fn reference_expiry_is_absolute_even_after_a_successful_lookup() {
    let mut cache = V2ContradictionAnalysisCache::new();
    let result = cache
        .store_hunt(
            "analysis".to_owned(),
            vec!["candidate".to_owned()],
            binding(),
            vec![finding()],
            100,
        )
        .unwrap();
    assert_eq!(result.expires_at_ms, 100 + ANALYSIS_REFERENCE_TTL_MS);

    let request = V2ContradictionProposalRequest {
        analysis_ref: "analysis".to_owned(),
        candidate_ids: vec!["candidate".to_owned()],
        estate_id: None,
    };
    cache.resolve_proposal(&request, &binding(), 101).unwrap();
    let refusal = cache
        .resolve_proposal(&request, &binding(), 100 + ANALYSIS_REFERENCE_TTL_MS)
        .unwrap_err();
    assert_eq!(refusal.code, "proposal_expired");
    assert!(refusal.retryable);
}

#[test]
fn proposal_never_reruns_hunt_and_requires_the_bound_context_and_revision() {
    let mut cache = V2ContradictionAnalysisCache::new();
    cache
        .store_hunt(
            "analysis".to_owned(),
            vec!["candidate".to_owned()],
            binding(),
            vec![finding()],
            100,
        )
        .unwrap();
    let request = V2ContradictionProposalRequest {
        analysis_ref: "analysis".to_owned(),
        candidate_ids: vec!["candidate".to_owned()],
        estate_id: None,
    };
    let mut changed = binding();
    changed.analysis_revision = "revision-2".to_owned();
    assert_eq!(
        cache.resolve_proposal(&request, &changed, 101).unwrap_err().code,
        "proposal_stale"
    );
    let mut other_caller = binding();
    other_caller.authorization_context = "caller-2-policy-7".to_owned();
    assert_eq!(
        cache.resolve_proposal(&request, &other_caller, 101).unwrap_err().code,
        "proposal_context_mismatch"
    );
}

struct CountingSource {
    calls: Cell<usize>,
}

impl V2ReadOnlyContradictionHuntSource for CountingSource {
    fn hunt(
        &self,
        _binding: &V2ContradictionAnalysisBinding,
    ) -> Result<Vec<V2ContradictionFinding>, String> {
        self.calls.set(self.calls.get() + 1);
        Ok(vec![finding()])
    }
}

#[test]
fn proposal_resolves_the_recorded_hunt_without_another_source_call() {
    let source = CountingSource { calls: Cell::new(0) };
    let mut cache = V2ContradictionAnalysisCache::new();
    execute_hunt(
        &source,
        &mut cache,
        "analysis".to_owned(),
        vec!["candidate".to_owned()],
        binding(),
        100,
    )
    .unwrap();
    let request = V2ContradictionProposalRequest {
        analysis_ref: "analysis".to_owned(),
        candidate_ids: vec!["candidate".to_owned()],
        estate_id: None,
    };
    cache.resolve_proposal(&request, &binding(), 101).unwrap();
    assert_eq!(source.calls.get(), 1);
}

#[test]
fn selected_unknown_candidate_is_rejected_without_substitution() {
    let mut cache = V2ContradictionAnalysisCache::new();
    cache
        .store_hunt(
            "analysis".to_owned(),
            vec!["candidate".to_owned()],
            binding(),
            vec![finding()],
            100,
        )
        .unwrap();
    let request = V2ContradictionProposalRequest {
        analysis_ref: "analysis".to_owned(),
        candidate_ids: vec!["different-candidate".to_owned()],
        estate_id: None,
    };
    assert_eq!(
        cache.resolve_proposal(&request, &binding(), 101).unwrap_err().code,
        "proposal_candidate_unavailable"
    );
}

#[test]
fn context_capacity_evicts_the_least_recent_reference_and_requires_restart() {
    let mut cache = V2ContradictionAnalysisCache::new();
    for index in 0..=MAX_LIVE_ANALYSES_PER_CONTEXT {
        cache
            .store_hunt(
                format!("analysis-{index:02}"),
                vec![format!("candidate-{index}")],
                binding(),
                vec![finding()],
                index as i64,
            )
            .unwrap();
    }
    assert_eq!(cache.live_reference_count(), MAX_LIVE_ANALYSES_PER_CONTEXT);
    let evicted = V2ContradictionProposalRequest {
        analysis_ref: "analysis-00".to_owned(),
        candidate_ids: vec!["candidate-0".to_owned()],
        estate_id: None,
    };
    assert_eq!(
        cache.resolve_proposal(&evicted, &binding(), 40).unwrap_err().code,
        "proposal_expired"
    );
}
