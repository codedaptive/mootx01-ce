// codechi:test zut
// ProposalKind wire strings: the named cases and the unknown-label fallback.

use genius_locus_kit::SchedulerProposalKind as ProposalKind;

// MARK: - ProposalKind round-trip (NK-1b)

/// Every named ProposalKind case round-trips through raw_value() →
/// from_raw() back to the same case. Mirrors Swift's
/// testProposalKindRawValueRoundTrip. The wire strings must match the
/// Swift rawValue table exactly for the parity contract.
#[test]
fn proposal_kind_raw_value_round_trip() {
    let cases: &[(&str, ProposalKind)] = &[
        ("by_reference_drift", ProposalKind::ByReferenceDrift),
        ("tournament_update", ProposalKind::TournamentUpdate),
        ("mining_pattern", ProposalKind::MiningPattern),
        ("discipline_violation", ProposalKind::DisciplineViolation),
        ("mutate_candidate", ProposalKind::MutateCandidate),
        ("amend", ProposalKind::Amend),
        ("test_propose", ProposalKind::TestPropose),
    ];
    for (raw, expected) in cases {
        // raw_value() → wire string
        assert_eq!(
            expected.raw_value(),
            *raw,
            "raw_value mismatch for {:?}",
            expected
        );
        // from_raw() → back to enum case
        assert_eq!(
            &ProposalKind::from_raw(raw),
            expected,
            "from_raw round-trip failed for {}",
            raw
        );
    }
}

/// Unknown labels map to Other(s) and preserve content verbatim.
/// Mirrors Swift's proposalKindUnknownLabelMapsToOther.
#[test]
fn proposal_kind_unknown_label_maps_to_other() {
    let kind = ProposalKind::from_raw("future_label");
    match kind {
        ProposalKind::Other(ref s) => assert_eq!(s, "future_label"),
        other => panic!("expected Other, got {:?}", other),
    }
    // round-trip: Other preserves its content through raw_value()
    assert_eq!(kind.raw_value(), "future_label");
}
