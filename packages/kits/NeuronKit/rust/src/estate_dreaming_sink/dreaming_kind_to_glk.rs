// estate_dreaming_sink/dreaming_kind_to_glk.rs
//
// The `dreaming_kind_to_glk` function.

/// Map a dreaming-cycle proposal `kind` label to the GLK Brain-layer
/// `ProposalKind`. The dreaming decision emits camelCase labels; the GLK
/// enum uses snake_case wire values. This mapping bridges the two.
pub(super) fn dreaming_kind_to_glk(kind: &str) -> genius_locus_kit::brain::scheduler::api::ProposalKind {
    use genius_locus_kit::brain::scheduler::api::ProposalKind;
    match kind {
        "miningPattern" | "miningPatternAdjustment" => ProposalKind::MiningPattern,
        "mutateCandidate" | "mutateDrawer" => ProposalKind::MutateCandidate,
        "enrichment" => ProposalKind::Enrichment,
        "newTunnel" => ProposalKind::Other("newTunnel".to_string()),
        "associationPromotion" => ProposalKind::Other("associationPromotion".to_string()),
        "recordObservation" => ProposalKind::DisciplineViolation,
        other => ProposalKind::Other(other.to_string()),
    }
}
