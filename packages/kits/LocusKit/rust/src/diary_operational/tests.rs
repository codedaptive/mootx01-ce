// codechi:test zit
use super::*;
use crate::diary_entry::DiaryEntry;

fn e_with(bits: i64) -> DiaryEntry {
    let mut e = DiaryEntry::new(
        "d".to_string(),
        "a".to_string(),
        "entry".to_string(),
        "topic".to_string(),
        "wing".to_string(),
        "room".to_string(),
        0,
        "test-v1".to_string(),
    );
    e.operational_bitmap = bits;
    e
}

#[test]
fn event_class_all_twelve_cases_decode_correctly() {
    let expected = [
        DiaryEventClass::Capture,
        DiaryEventClass::Mutation,
        DiaryEventClass::Withdraw,
        DiaryEventClass::Expunge,
        DiaryEventClass::Propose,
        DiaryEventClass::Associate,
        DiaryEventClass::Learn,
        DiaryEventClass::SignalEmission,
        DiaryEventClass::Maintenance,
        DiaryEventClass::Migration,
        DiaryEventClass::Training,
        DiaryEventClass::AuditTombstone,
    ];
    for (raw, want) in expected.iter().enumerate() {
        assert_eq!(e_with(raw as i64).event_class(), *want);
    }
}

#[test]
fn event_class_reserved_raws_fall_back_to_capture() {
    for raw in 12..=15i64 {
        assert_eq!(e_with(raw).event_class(), DiaryEventClass::Capture);
    }
}

#[test]
fn severity_decodes_scale_gapped_raws() {
    assert_eq!(e_with(0).severity(), DiarySeverity::Trace);
    assert_eq!(e_with(2 << 4).severity(), DiarySeverity::Info);
    assert_eq!(e_with(4 << 4).severity(), DiarySeverity::Warning);
    assert_eq!(e_with(6 << 4).severity(), DiarySeverity::Error);
}

#[test]
fn severity_scale_gap_sentinels_fall_back_to_trace() {
    for raw in [1i64, 3, 5, 7] {
        assert_eq!(e_with(raw << 4).severity(), DiarySeverity::Trace);
    }
}

#[test]
fn severity_ordering_matches_raw_values() {
    assert!(DiarySeverity::Trace < DiarySeverity::Info);
    assert!(DiarySeverity::Info < DiarySeverity::Warning);
    assert!(DiarySeverity::Warning < DiarySeverity::Error);
}

#[test]
fn actor_class_decodes_bits_seven_through_nine() {
    assert_eq!(e_with(0).actor_class(), DiaryActorClass::User);
    assert_eq!(
        e_with(1 << 7).actor_class(),
        DiaryActorClass::SubstrateDaemon
    );
    assert_eq!(e_with(2 << 7).actor_class(), DiaryActorClass::McpAgent);
    assert_eq!(e_with(3 << 7).actor_class(), DiaryActorClass::MigrationTool);
    assert_eq!(
        e_with(4 << 7).actor_class(),
        DiaryActorClass::FederationPeer
    );
    // raws 5–7 reserved → User fallback
    assert_eq!(e_with(5 << 7).actor_class(), DiaryActorClass::User);
    assert_eq!(e_with(7 << 7).actor_class(), DiaryActorClass::User);
}

#[test]
fn batch_membership_decodes_bits_ten_through_twelve() {
    assert_eq!(
        e_with(0).batch_membership(),
        DiaryBatchMembership::Standalone
    );
    assert_eq!(
        e_with(1 << 10).batch_membership(),
        DiaryBatchMembership::BatchStart
    );
    assert_eq!(
        e_with(2 << 10).batch_membership(),
        DiaryBatchMembership::BatchMember
    );
    assert_eq!(
        e_with(3 << 10).batch_membership(),
        DiaryBatchMembership::BatchEnd
    );
    assert_eq!(
        e_with(4 << 10).batch_membership(),
        DiaryBatchMembership::Standalone
    );
}

#[test]
fn requires_followup_is_bit_thirteen() {
    assert!(!e_with(0).requires_followup());
    assert!(e_with(1 << 13).requires_followup());
    assert!(!e_with((1 << 14) | (1 << 12)).requires_followup());
}

#[test]
fn reserved_high_bits_are_ignored() {
    let e = e_with((1 << 30) | (1 << 50));
    assert_eq!(e.event_class(), DiaryEventClass::Capture);
    assert_eq!(e.severity(), DiarySeverity::Trace);
    assert_eq!(e.actor_class(), DiaryActorClass::User);
    assert_eq!(e.batch_membership(), DiaryBatchMembership::Standalone);
    assert!(!e.requires_followup());
}
