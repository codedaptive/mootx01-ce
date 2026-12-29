// codechi:test rit
//! As-of projection: historical state reconstructed across both tiers.

use substrate_types::hlc::HLC;

use genius_locus_kit::audit::{
    AuditProjectionFold, AuditTier, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue,
    UnifiedAuditVerb,
};

use super::support::{ROW_A, ROW_B};

#[test]
fn as_of_reconstruction_spans_both_tiers() {
    let t10 = HLC::new(10, 0, 1);
    let t20 = HLC::new(20, 0, 1);
    let t30 = HLC::new(30, 0, 1);
    let log = UnifiedAuditLog::with_entries([
        UnifiedAuditEntry::new(
            AuditTier::Locus,
            t10,
            UnifiedAuditVerb::Capture,
            ROW_A,
            "adjective.state",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Bitmap(0b0001),
            None,
        ),
        UnifiedAuditEntry::new(
            AuditTier::Rag,
            t20,
            UnifiedAuditVerb::Capture,
            ROW_B,
            "chunk.tokens",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Integer(100),
            None,
        ),
        UnifiedAuditEntry::new(
            AuditTier::Locus,
            t30,
            UnifiedAuditVerb::Mutate,
            ROW_A,
            "adjective.state",
            UnifiedAuditValue::Null,
            UnifiedAuditValue::Bitmap(0b0011),
            None,
        ),
    ]);

    let as_of_20 = AuditProjectionFold::project_as_of(&log, t20);
    assert_eq!(
        as_of_20
            .row(AuditTier::Locus, ROW_A)
            .unwrap()
            .fields
            .get("adjective.state"),
        Some(&UnifiedAuditValue::Bitmap(0b0001))
    );
    assert_eq!(
        as_of_20
            .row(AuditTier::Rag, ROW_B)
            .unwrap()
            .fields
            .get("chunk.tokens"),
        Some(&UnifiedAuditValue::Integer(100))
    );

    let as_of_30 = AuditProjectionFold::project_as_of(&log, t30);
    assert_eq!(
        as_of_30
            .row(AuditTier::Locus, ROW_A)
            .unwrap()
            .fields
            .get("adjective.state"),
        Some(&UnifiedAuditValue::Bitmap(0b0011))
    );

    let as_of_zero = AuditProjectionFold::project_as_of(&log, HLC::ZERO);
    assert!(as_of_zero.is_empty());
}
