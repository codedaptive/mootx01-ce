// brain/scheduler/api/proposal_frame.rs — the brain-layer proposal frame.

use super::{ProposalKind, RowID};

/// Brain-layer proposal frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalFrame {
    pub target: RowID,
    /// Typed proposal taxonomy. See `ProposalKind` for the full
    /// vocabulary including production labels and test cases.
    pub kind: ProposalKind,
    pub justification: Option<String>,
}
