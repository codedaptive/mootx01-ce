//! The memory a mutation authority resolved inside the caller's ceiling.

/// A drawer resolved inside the caller's ceiling: its stored id text and
/// whether it is still a proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ResolvedMemory {
    pub stored_id: String,
    pub is_proposal: bool,
}
