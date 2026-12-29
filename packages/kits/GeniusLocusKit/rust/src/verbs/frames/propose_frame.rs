// propose_frame.rs: the propose verb's frame.

use super::RowId;

/// Propose frame. The coordinator maps
/// the Brain-layer `ProposalKind` to the substrate `ProposalKind`
/// before persistence; the substrate-axis enum's raw value is what
/// is written to storage, not the GLK `ProposalKind` raw value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposeFrame {
    pub target: RowId,
    /// Typed proposal taxonomy. See `ProposalKind` for the full
    /// vocabulary including production labels and test cases.
    pub kind: crate::brain::scheduler::api::ProposalKind,
    pub justification: Option<String>,
}
