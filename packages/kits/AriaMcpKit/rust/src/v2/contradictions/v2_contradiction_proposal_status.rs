/// The three outcomes of the atomic filing operation. The
/// replay identity is the selected `(analysis_ref, candidate_id)` pair, while
/// the persisted edge identity is always the actual tunnel ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2ContradictionProposalStatus {
    Created { tunnel_id: String, lifecycle: String },
    Existing { tunnel_id: String, lifecycle: String },
    Settled,
}
