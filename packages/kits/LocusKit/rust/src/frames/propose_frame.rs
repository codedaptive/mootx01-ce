/// Slots for the `propose` verb.
///
/// `kind` uses `crate::proposal_operational::ProposalKind` (Int-based substrate axis) — distinct
/// from the GLK `ProposalKind` (String-based Brain routing labels).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposeFrame {
    /// The row this proposal is about. Must be non-empty.
    pub target: String,
    /// Substrate-axis proposal kind (cookbook §2.4 bits 0–5).
    /// Uses the `ProposalKind` Int enum from `proposal_operational.rs`.
    pub kind: crate::proposal_operational::ProposalKind,
    /// Optional free-text justification.
    pub justification: Option<String>,
    /// Who or what confirms this proposal (cookbook §2.4 bits 12–17). Defaults
    /// to `Human` (raw 0).
    pub confirmation: crate::proposal_operational::ProposalConfirmationSource,
    /// What class of producer generated this proposal (cookbook §2.4 bits
    /// 18–23). Defaults to `DreamingDaemon` (raw 0). Daemon-emitted proposals
    /// should set their true producer class so provenance reflects reality
    /// rather than the zero fallback.
    pub generated_by: crate::proposal_operational::ProposalGeneratedByClass,
    /// Coarse confidence bucket for this proposal (cookbook §2.4 bits 24–29).
    /// Defaults to `Null` (raw 0).
    pub confidence: crate::proposal_operational::ProposalConfidenceBucket,
}
