// codechi:test zit
use super::support::*;

#[test]
fn propose_with_nonexistent_target_returns_drawer_not_found() {
    let estate = make_estate();
    let err = estate
        .propose(
            crate::frames::ProposeFrame::new(
                "nonexistent-row",
                crate::proposal_operational::ProposalKind::NewTunnel,
            ),
            1_700_000_000,
        )
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}

#[test]
fn propose_with_existing_target_returns_proposal() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "content", "room-a");
    let proposal = estate
        .propose(
            crate::frames::ProposeFrame::new(
                &drawer.id,
                crate::proposal_operational::ProposalKind::MutateDrawer,
            ),
            1_700_000_000,
        )
        .expect("propose should succeed with an existing target");
    assert_eq!(proposal.target_row_id, drawer.id);
    // Adjective bitmap: state .pending (raw 1) at bits 0–5.
    assert_ne!(proposal.adjective_bitmap, 0);
}

// The propose verb wires the three provenance operational axes
// (confirmation 12–17, generated-by 18–23, confidence 24–29) from the frame
// into the proposal's operational bitmap, at the exact positions the read
// accessors in proposal_operational.rs decode.

#[test]
fn propose_non_default_provenance_round_trips_through_store() {
    use crate::proposal_operational::{
        ProposalConfidenceBucket, ProposalConfirmationSource, ProposalGeneratedByClass,
        ProposalKind, ProposalTargetObjectType,
    };
    let estate = make_estate();
    let drawer = basic_capture(&estate, "content", "room-a");

    // Distinct non-zero value on each provenance axis so a cross-wired shift
    // would surface as a mismatched read.
    let mut frame = crate::frames::ProposeFrame::new(&drawer.id, ProposalKind::MutateDrawer);
    frame.confirmation = ProposalConfirmationSource::Agent; // raw 1, bits 12–17
    frame.generated_by = ProposalGeneratedByClass::Manual; // raw 3, bits 18–23
    frame.confidence = ProposalConfidenceBucket::High; // raw 32, bits 24–29

    let returned = estate.propose(frame, 1_700_000_000).expect("propose");

    // 1) the returned value carries the axes.
    assert_eq!(returned.proposal_kind(), ProposalKind::MutateDrawer);
    assert_eq!(returned.target_object_type(), ProposalTargetObjectType::Drawer);
    assert_eq!(returned.confirmation_source(), ProposalConfirmationSource::Agent);
    assert_eq!(returned.generated_by_class(), ProposalGeneratedByClass::Manual);
    assert_eq!(returned.confidence_bucket(), ProposalConfidenceBucket::High);

    // 2) the same values survive a store round-trip.
    let reloaded = estate
        .store
        .get_proposal(&returned.id)
        .expect("get_proposal")
        .expect("proposal present after round-trip");
    assert_eq!(reloaded.operational_bitmap, returned.operational_bitmap);
    assert_eq!(reloaded.confirmation_source(), ProposalConfirmationSource::Agent);
    assert_eq!(reloaded.generated_by_class(), ProposalGeneratedByClass::Manual);
    assert_eq!(reloaded.confidence_bucket(), ProposalConfidenceBucket::High);
}

#[test]
fn propose_each_provenance_value_writes_to_own_window() {
    use crate::proposal_operational::{
        ProposalConfidenceBucket, ProposalConfirmationSource, ProposalGeneratedByClass,
        ProposalKind, ProposalTargetObjectType,
    };
    let estate = make_estate();
    let drawer = basic_capture(&estate, "content", "room-a");

    // Exhaustively walk every confirmation × generated-by × confidence value
    // so any width/shift error on one axis surfaces on that axis without
    // disturbing the other two.
    let confirmations = [
        ProposalConfirmationSource::Human,
        ProposalConfirmationSource::Agent,
        ProposalConfirmationSource::AutomatedThreshold,
        ProposalConfirmationSource::Actuator,
    ];
    let generators = [
        ProposalGeneratedByClass::DreamingDaemon,
        ProposalGeneratedByClass::McpAgent,
        ProposalGeneratedByClass::FederationSync,
        ProposalGeneratedByClass::Manual,
        ProposalGeneratedByClass::TierAggregator,
    ];
    let confidences = [
        ProposalConfidenceBucket::Null,
        ProposalConfidenceBucket::Low,
        ProposalConfidenceBucket::Medium,
        ProposalConfidenceBucket::High,
        ProposalConfidenceBucket::Verified,
    ];

    for &c in &confirmations {
        for &g in &generators {
            for &conf in &confidences {
                let mut frame =
                    crate::frames::ProposeFrame::new(&drawer.id, ProposalKind::NewKGFact);
                frame.confirmation = c;
                frame.generated_by = g;
                frame.confidence = conf;
                let p = estate.propose(frame, 1_700_000_000).expect("propose");
                assert_eq!(p.proposal_kind(), ProposalKind::NewKGFact);
                assert_eq!(p.target_object_type(), ProposalTargetObjectType::Drawer);
                assert_eq!(p.confirmation_source(), c);
                assert_eq!(p.generated_by_class(), g);
                assert_eq!(p.confidence_bucket(), conf);
            }
        }
    }
}

#[test]
fn propose_default_frame_is_byte_identical_to_pre_wire_bitmap() {
    use crate::proposal_operational::{
        ProposalConfidenceBucket, ProposalConfirmationSource, ProposalGeneratedByClass,
        ProposalKind, ProposalTargetObjectType,
    };
    let estate = make_estate();
    let drawer = basic_capture(&estate, "content", "room-a");

    // The expected value sets only kind (bits 0–5) and target object type
    // Drawer=0 (bits 6–11); the provenance windows stay zero.
    // Reconstruct that exact value independently.
    let mut expected = bit_field::write_field(ProposalKind::MutateDrawer.raw_value(), 0i64, 0, 6);
    expected =
        bit_field::write_field(ProposalTargetObjectType::Drawer.raw_value(), expected, 6, 6);

    // A frame built via `new` takes the provenance defaults
    // (Human / DreamingDaemon / Null), all raw 0.
    let frame = crate::frames::ProposeFrame::new(&drawer.id, ProposalKind::MutateDrawer);
    let p = estate.propose(frame, 1_700_000_000).expect("propose");

    assert_eq!(p.operational_bitmap, expected);
    assert_eq!(p.confirmation_source(), ProposalConfirmationSource::Human);
    assert_eq!(p.generated_by_class(), ProposalGeneratedByClass::DreamingDaemon);
    assert_eq!(p.confidence_bucket(), ProposalConfidenceBucket::Null);
}
