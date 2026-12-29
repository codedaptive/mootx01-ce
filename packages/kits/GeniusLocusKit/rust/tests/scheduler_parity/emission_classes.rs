// codechi:test zit
// 1 and 2: the emission-class vocabulary and each emission's class tag.

use genius_locus_kit::{
    SchedulerAssociationFrame as AssociationFrame, SchedulerDiagnosticReport as DiagnosticReport,
    SchedulerMutationKind as MutationKind, SchedulerProposalFrame as ProposalFrame,
    SchedulerProposalKind as ProposalKind, SchedulerSignalEmission as SignalEmission, EMISSION_CLASS_TAGS,
};

#[test]
fn emission_class_tags_match_swift_vocabulary() {
    assert_eq!(
        EMISSION_CLASS_TAGS,
        ["propose", "associate", "mutate_candidate", "diagnostic"]
    );
}

#[test]
fn class_tag_per_emission_matches_swift_strings() {
    // "k" was a single-char stub placeholder used before ProposalKind
    // was typed. It maps to Other("k") per the Known Ambiguity 1
    // decision: it is not a production or test label.
    let propose = SignalEmission::Propose(ProposalFrame {
        target: "row-A".into(),
        kind: ProposalKind::Other("k".to_string()),
        justification: None,
    });
    let associate = SignalEmission::Associate(AssociationFrame {
        a: "row-A".into(),
        b: "row-B".into(),
        weight: 1.0,
    });
    let mutate = SignalEmission::MutateCandidate {
        row_id: "row-A".into(),
        kind: MutationKind::Confirm,
    };
    let diag = SignalEmission::Diagnostic(DiagnosticReport {
        title: "t".into(),
        detail: "d".into(),
        observed_at_nanos: 0,
    });
    assert_eq!(propose.class_tag(), "propose");
    assert_eq!(associate.class_tag(), "associate");
    assert_eq!(mutate.class_tag(), "mutate_candidate");
    assert_eq!(diag.class_tag(), "diagnostic");
}
