use super::ProposeFrame;

impl ProposeFrame {
    /// Create a `ProposeFrame` with a target and kind. `justification` defaults
    /// to `None`; the three provenance axes default to their raw-0 values
    /// (`Human` / `DreamingDaemon` / `Null`).
    pub fn new(target: impl Into<String>, kind: crate::proposal_operational::ProposalKind) -> Self {
        Self {
            target: target.into(),
            kind,
            justification: None,
            confirmation: crate::proposal_operational::ProposalConfirmationSource::Human,
            generated_by: crate::proposal_operational::ProposalGeneratedByClass::DreamingDaemon,
            confidence: crate::proposal_operational::ProposalConfidenceBucket::Null,
        }
    }
}
