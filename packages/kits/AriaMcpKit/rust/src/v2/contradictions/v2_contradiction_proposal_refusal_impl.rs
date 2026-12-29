use super::tool_names::CONTRADICTION_HUNT_TOOL;
use super::v2_contradiction_proposal_refusal::V2ContradictionProposalRefusal;

impl V2ContradictionProposalRefusal {
    pub(super) fn expired() -> Self {
        Self {
            code: "proposal_expired",
            message: "the contradiction analysis reference expired or was evicted; run the hunt again".to_owned(),
            retryable: true,
            recovery: CONTRADICTION_HUNT_TOOL,
        }
    }

    pub(super) fn stale() -> Self {
        Self {
            code: "proposal_stale",
            message: "the contradiction analysis is stale; run the hunt again".to_owned(),
            retryable: true,
            recovery: CONTRADICTION_HUNT_TOOL,
        }
    }

    pub(super) fn context_mismatch() -> Self {
        Self {
            code: "proposal_context_mismatch",
            message: "the contradiction analysis belongs to a different authorization context".to_owned(),
            retryable: false,
            recovery: CONTRADICTION_HUNT_TOOL,
        }
    }

    pub(super) fn estate_mismatch() -> Self {
        Self {
            code: "proposal_estate_mismatch",
            message: "estate_id does not match the contradiction analysis reference".to_owned(),
            retryable: false,
            recovery: CONTRADICTION_HUNT_TOOL,
        }
    }

    pub(super) fn unknown_candidate(candidate_id: &str) -> Self {
        Self {
            code: "proposal_candidate_unavailable",
            message: format!("candidate ID {candidate_id:?} is not available in this analysis"),
            retryable: true,
            recovery: CONTRADICTION_HUNT_TOOL,
        }
    }
}
