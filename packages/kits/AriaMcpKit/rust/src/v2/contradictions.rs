//! Typed v2 contradiction hunt and proposal-reference core.
//!
//! Hunt uses the direct read-only GeniusLocusKit tiered-search seam. Proposal
//! uses its explicit selected-candidate seam, which routes through LocusKit's
//! serializable fresh-read, validation, deduplication, and insertion boundary.

mod cache_limits;
mod candidate_evidence_from_drawers;
mod coordinator_candidate_evidence;
mod execute_coordinator_hunt;
mod execute_coordinator_proposal;
mod execute_hunt;
mod hunt_from_coordinator;
mod operation_failed;
mod replay_identity;
mod serialized_len;
mod stored_analysis;
mod tool_names;
mod v2_contradiction_analysis_binding;
mod v2_contradiction_analysis_cache;
mod v2_contradiction_analysis_cache_eviction;
mod v2_contradiction_analysis_cache_impl;
mod v2_contradiction_analysis_cache_resolve;
mod v2_contradiction_analysis_cache_store;
mod v2_contradiction_cache_error;
mod v2_contradiction_candidate;
mod v2_contradiction_candidate_evidence;
mod v2_contradiction_candidate_impl;
mod v2_contradiction_finding;
mod v2_contradiction_hunt_error;
mod v2_contradiction_hunt_request;
mod v2_contradiction_hunt_request_impl;
mod v2_contradiction_hunt_result;
mod v2_contradiction_proposal_refusal;
mod v2_contradiction_proposal_refusal_impl;
mod v2_contradiction_proposal_request;
mod v2_contradiction_proposal_request_impl;
mod v2_contradiction_proposal_status;
mod v2_contradiction_proposal_status_serialize;
mod v2_read_only_contradiction_hunt_source;
#[cfg(test)]
mod replay_identity_tests;

pub use cache_limits::{
    ANALYSIS_REFERENCE_TTL_MS, MAX_ANALYSIS_RETAINED_BYTES, MAX_CANDIDATES_PER_ANALYSIS, MAX_LIVE_ANALYSES_PER_CONTEXT,
    MAX_LIVE_ANALYSES_SERVER_WIDE,
};
pub use candidate_evidence_from_drawers::candidate_evidence_from_drawers;
pub use coordinator_candidate_evidence::coordinator_candidate_evidence;
pub use execute_coordinator_hunt::execute_coordinator_hunt;
pub use execute_coordinator_proposal::execute_coordinator_proposal;
pub use execute_hunt::execute_hunt;
pub use hunt_from_coordinator::hunt_from_coordinator;
pub use tool_names::{CONTRADICTION_HUNT_TOOL, CONTRADICTION_PROPOSE_TOOL};
pub use v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
pub use v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;
pub use v2_contradiction_cache_error::V2ContradictionCacheError;
pub use v2_contradiction_candidate::V2ContradictionCandidate;
pub use v2_contradiction_candidate_evidence::V2ContradictionCandidateEvidence;
pub use v2_contradiction_finding::V2ContradictionFinding;
pub use v2_contradiction_hunt_error::V2ContradictionHuntError;
pub use v2_contradiction_hunt_request::V2ContradictionHuntRequest;
pub use v2_contradiction_hunt_result::V2ContradictionHuntResult;
pub use v2_contradiction_proposal_refusal::V2ContradictionProposalRefusal;
pub use v2_contradiction_proposal_request::V2ContradictionProposalRequest;
pub use v2_contradiction_proposal_status::V2ContradictionProposalStatus;
pub use v2_read_only_contradiction_hunt_source::V2ReadOnlyContradictionHuntSource;
