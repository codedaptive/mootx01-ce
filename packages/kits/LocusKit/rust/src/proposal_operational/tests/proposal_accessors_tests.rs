// codechi:test zit
use super::*;

#[test]
fn proposal_kind_decodes_low_six_bits() {
    for (raw, expected) in [
        (0, ProposalKind::NewTunnel),
        (1, ProposalKind::MutateDrawer),
        (2, ProposalKind::WithdrawDrawer),
        (3, ProposalKind::NewKGFact),
        (4, ProposalKind::AssociationPromotion),
        (5, ProposalKind::MiningPatternAdjustment),
        (6, ProposalKind::ActionProposal),
        (7, ProposalKind::RecordObservation),
        (8, ProposalKind::TierAdvisory),
    ] {
        assert_eq!(p_with(raw).proposal_kind(), expected);
    }
}

#[test]
fn proposal_kind_reserved_raws_fall_back_to_new_tunnel() {
    for raw in 9..=63i64 {
        assert_eq!(p_with(raw).proposal_kind(), ProposalKind::NewTunnel);
    }
}

#[test]
fn target_object_type_decodes_bits_six_through_eleven() {
    for (raw, expected) in [
        (0, ProposalTargetObjectType::Drawer),
        (1, ProposalTargetObjectType::Tunnel),
        (2, ProposalTargetObjectType::Kgfact),
        (3, ProposalTargetObjectType::Association),
        (4, ProposalTargetObjectType::NoneBrandNew),
        (5, ProposalTargetObjectType::AmbientSample),
        (6, ProposalTargetObjectType::SystemState),
    ] {
        assert_eq!(p_with(raw << 6).target_object_type(), expected);
    }
    // Reserved raw 7 falls back to Drawer.
    assert_eq!(
        p_with(7 << 6).target_object_type(),
        ProposalTargetObjectType::Drawer
    );
}

#[test]
fn confirmation_source_decodes_bits_twelve_through_seventeen() {
    assert_eq!(
        p_with(0).confirmation_source(),
        ProposalConfirmationSource::Human
    );
    assert_eq!(
        p_with(1 << 12).confirmation_source(),
        ProposalConfirmationSource::Agent
    );
    assert_eq!(
        p_with(2 << 12).confirmation_source(),
        ProposalConfirmationSource::AutomatedThreshold
    );
    assert_eq!(
        p_with(3 << 12).confirmation_source(),
        ProposalConfirmationSource::Actuator
    );
    assert_eq!(
        p_with(4 << 12).confirmation_source(),
        ProposalConfirmationSource::Human
    );
}

#[test]
fn generated_by_class_decodes_bits_eighteen_through_twenty_three() {
    assert_eq!(
        p_with(0).generated_by_class(),
        ProposalGeneratedByClass::DreamingDaemon
    );
    assert_eq!(
        p_with(1 << 18).generated_by_class(),
        ProposalGeneratedByClass::McpAgent
    );
    assert_eq!(
        p_with(2 << 18).generated_by_class(),
        ProposalGeneratedByClass::FederationSync
    );
    assert_eq!(
        p_with(3 << 18).generated_by_class(),
        ProposalGeneratedByClass::Manual
    );
    assert_eq!(
        p_with(4 << 18).generated_by_class(),
        ProposalGeneratedByClass::TierAggregator
    );
    assert_eq!(
        p_with(5 << 18).generated_by_class(),
        ProposalGeneratedByClass::DreamingDaemon
    );
}

#[test]
fn confidence_bucket_decodes_scale_gapped_raws() {
    assert_eq!(
        p_with(0).confidence_bucket(),
        ProposalConfidenceBucket::Null
    );
    assert_eq!(
        p_with(8 << 24).confidence_bucket(),
        ProposalConfidenceBucket::Low
    );
    assert_eq!(
        p_with(16 << 24).confidence_bucket(),
        ProposalConfidenceBucket::Medium
    );
    assert_eq!(
        p_with(32 << 24).confidence_bucket(),
        ProposalConfidenceBucket::High
    );
    assert_eq!(
        p_with(48 << 24).confidence_bucket(),
        ProposalConfidenceBucket::Verified
    );
}

#[test]
fn confidence_bucket_scale_gap_sentinels_fall_back_to_null() {
    for raw in [1i64, 2, 4, 7, 9, 15, 17, 31, 33, 47, 49, 63] {
        assert_eq!(
            p_with(raw << 24).confidence_bucket(),
            ProposalConfidenceBucket::Null
        );
    }
}

#[test]
fn composite_operational_round_trips_all_axes() {
    // kind=MutateDrawer(1) | target=Tunnel(1)<<6 | confirm=Agent(1)<<12
    // | genby=Manual(3)<<18 | confidence=High(32)<<24
    let raw: i64 = 1 | (1 << 6) | (1 << 12) | (3 << 18) | (32 << 24);
    let p = p_with(raw);
    assert_eq!(p.proposal_kind(), ProposalKind::MutateDrawer);
    assert_eq!(p.target_object_type(), ProposalTargetObjectType::Tunnel);
    assert_eq!(p.confirmation_source(), ProposalConfirmationSource::Agent);
    assert_eq!(p.generated_by_class(), ProposalGeneratedByClass::Manual);
    assert_eq!(p.confidence_bucket(), ProposalConfidenceBucket::High);
}
