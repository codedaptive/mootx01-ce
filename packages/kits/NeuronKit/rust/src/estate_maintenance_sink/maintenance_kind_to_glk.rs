// estate_maintenance_sink/maintenance_kind_to_glk.rs
//
// The `maintenance_kind_to_glk` function.

use genius_locus_kit::brain::scheduler::api::ProposalKind;

/// Map a maintenance-cycle proposal `kind` label to the GLK Brain-layer
/// `ProposalKind`.
///
/// Decay and tombstone (`mutateCandidate`, also spelled `mutateDrawer`) map to
/// `MutateCandidate`, `enrichment` to `Enrichment`, `byReferenceDrift` to
/// `ByReferenceDrift`, `disciplineViolation` (a forbidden combination, I-3) to
/// `DisciplineViolation`. An `other:<x>` label maps to `Other(x)` with the prefix
/// stripped (Swift files audit integrity as `.other("audit_integrity")`); any
/// other label passes through as `Other(label)`.
pub(super) fn maintenance_kind_to_glk(kind: &str) -> ProposalKind {
    match kind {
        "mutateCandidate" | "mutateDrawer" => ProposalKind::MutateCandidate,
        "enrichment" => ProposalKind::Enrichment,
        "byReferenceDrift" => ProposalKind::ByReferenceDrift,
        "disciplineViolation" => ProposalKind::DisciplineViolation,
        other => match other.strip_prefix("other:") {
            Some(label) => ProposalKind::Other(label.to_string()),
            None => ProposalKind::Other(other.to_string()),
        },
    }
}
