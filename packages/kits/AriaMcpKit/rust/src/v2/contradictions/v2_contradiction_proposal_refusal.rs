/// An expected operational refusal from proposal reference resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ContradictionProposalRefusal {
    pub code: &'static str,
    pub message: String,
    pub retryable: bool,
    pub recovery: &'static str,
}
