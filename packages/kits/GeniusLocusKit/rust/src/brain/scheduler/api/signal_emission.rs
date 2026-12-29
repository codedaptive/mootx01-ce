// brain/scheduler/api/signal_emission.rs — the four emission classes.

use super::{AssociationFrame, DiagnosticReport, MutationKind, ProposalFrame, RowID};

/// Architecture spec §11.1. Exactly four cases; the conformance gate
/// asserts each `class_tag` returns its documented string.
#[derive(Debug, Clone, PartialEq)]
pub enum SignalEmission {
    Propose(ProposalFrame),
    Associate(AssociationFrame),
    MutateCandidate { row_id: RowID, kind: MutationKind },
    Diagnostic(DiagnosticReport),
}

impl SignalEmission {
    pub fn class_tag(&self) -> &'static str {
        match self {
            SignalEmission::Propose(_) => "propose",
            SignalEmission::Associate(_) => "associate",
            SignalEmission::MutateCandidate { .. } => "mutate_candidate",
            SignalEmission::Diagnostic(_) => "diagnostic",
        }
    }
}
