// codechi:test rit
use super::maintenance_kind_to_glk::maintenance_kind_to_glk;
use genius_locus_kit::brain::scheduler::api::ProposalKind;

#[test]
fn maintenance_kind_to_glk_maps_all_labels() {
    let cases = [
        ("mutateCandidate", ProposalKind::MutateCandidate),
        ("mutateDrawer", ProposalKind::MutateCandidate),
        ("enrichment", ProposalKind::Enrichment),
        ("byReferenceDrift", ProposalKind::ByReferenceDrift),
        ("disciplineViolation", ProposalKind::DisciplineViolation),
        ("other:audit_integrity", ProposalKind::Other("audit_integrity".into())),
        ("unknown", ProposalKind::Other("unknown".into())),
    ];
    for (input, expected) in cases {
        assert_eq!(maintenance_kind_to_glk(input), expected, "{input}");
    }
}
