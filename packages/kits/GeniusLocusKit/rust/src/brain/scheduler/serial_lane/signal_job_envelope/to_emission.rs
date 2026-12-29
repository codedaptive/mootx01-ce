// `SignalJobEnvelope::to_emission`: decodes a wire envelope back into its
// `(SignalID, SignalEmission)` pair.

use super::SignalJobEnvelope;
use crate::brain::scheduler::api::*;

impl SignalJobEnvelope {
    /// Decode the envelope back into a `(SignalID, SignalEmission)` pair.
    /// Returns `None` when the payload is corrupt or the class_tag is
    /// unrecognized — the drain loop treats these as permanently blocked and
    /// replies `ObservationStatus::Blocked`.
    pub(crate) fn to_emission(&self) -> Option<(SignalID, SignalEmission)> {
        let signal_id = SignalID(self.signal_id.clone());
        let emission = match self.class_tag.as_str() {
            "propose" => SignalEmission::Propose(ProposalFrame {
                target: self.propose_target.clone()?,
                kind: ProposalKind::from_raw(self.propose_kind.as_deref().unwrap_or("")),
                justification: self.propose_justification.clone(),
            }),
            "associate" => SignalEmission::Associate(AssociationFrame {
                a: self.associate_a.clone()?,
                b: self.associate_b.clone()?,
                weight: self.associate_weight?,
            }),
            "mutate_candidate" => SignalEmission::MutateCandidate {
                row_id: self.propose_target.clone()?,
                kind: MutationKind::from_tag(self.mutate_kind.as_deref().unwrap_or("")),
            },
            "diagnostic" => SignalEmission::Diagnostic(DiagnosticReport {
                title: self.diagnostic_title.clone().unwrap_or_default(),
                detail: self.diagnostic_detail.clone().unwrap_or_default(),
                observed_at_nanos: self.diagnostic_observed_at_nanos.unwrap_or(0),
            }),
            _ => return None,
        };
        Some((signal_id, emission))
    }
}
