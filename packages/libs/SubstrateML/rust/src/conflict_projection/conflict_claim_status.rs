//! `ConflictClaimStatus`: a claim's lifecycle status.

// ---------------------------------------------------------------------------
// Signature
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictClaimStatus {
    Asserted,
    Proposed,
    Withdrawn,
    Rejected,
}
