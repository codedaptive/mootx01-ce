// codechi:test rit
//! Projected row state: sticky tombstones, and rows scoped by tier.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditProjectionFold, AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog,
    UnifiedAuditValue, UnifiedAuditVerb,
};

use super::support::{entry, ROW_A};

#[test]
fn withdraw_and_expunge_are_sticky_tombstones() {
    let events = vec![
        entry(
            AuditTier::Locus,
            10,
            ROW_A,
            "f",
            UnifiedAuditValue::Bitmap(1),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Locus,
            20,
            ROW_A,
            "f",
            UnifiedAuditValue::Bitmap(2),
            UnifiedAuditVerb::Withdraw,
        ),
        entry(
            AuditTier::Locus,
            30,
            ROW_A,
            "f",
            UnifiedAuditValue::Bitmap(3),
            UnifiedAuditVerb::Expunge,
        ),
        entry(
            AuditTier::Locus,
            40,
            ROW_A,
            "f",
            UnifiedAuditValue::Bitmap(9),
            UnifiedAuditVerb::Mutate,
        ),
    ];
    let p = AuditProjectionFold::project(&UnifiedAuditLog::with_entries(events));
    let row = p.row(AuditTier::Locus, ROW_A).unwrap();
    assert!(row.withdrawn);
    assert!(row.expunged);
}

#[test]
fn row_scoping_honors_tier() {
    let shared = EntryUUID([0x99; 16]);
    let events = vec![
        UnifiedAuditEntry::new(
            AuditTier::Locus,
            HLC::new(10, 0, 1),
            UnifiedAuditVerb::Capture,
            shared,
            "f",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Integer(1),
            None,
        ),
        UnifiedAuditEntry::new(
            AuditTier::Rag,
            HLC::new(20, 0, 1),
            UnifiedAuditVerb::Capture,
            shared,
            "g",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Integer(2),
            None,
        ),
    ];
    let p = AuditProjectionFold::project(&UnifiedAuditLog::with_entries(events));
    assert_eq!(p.count(), 2);
    assert!(p.row(AuditTier::Locus, shared).is_some());
    assert!(p.row(AuditTier::Rag, shared).is_some());
}
