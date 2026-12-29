// codechi:test zit
//! The audit entry content id: deterministic, and tier-sensitive.

use genius_locus_kit::audit::{AuditTier, UnifiedAuditValue, UnifiedAuditVerb};

use super::support::{entry, ROW_A};

#[test]
fn entry_id_is_deterministic() {
    let a = entry(
        AuditTier::Locus,
        1000,
        ROW_A,
        "adjective.state",
        UnifiedAuditValue::Bitmap(0x01),
        UnifiedAuditVerb::Capture,
    );
    let b = entry(
        AuditTier::Locus,
        1000,
        ROW_A,
        "adjective.state",
        UnifiedAuditValue::Bitmap(0x01),
        UnifiedAuditVerb::Capture,
    );
    assert_eq!(a.id, b.id);
    assert_eq!(a.id.len(), 32);
}

#[test]
fn entry_id_differs_when_tier_differs() {
    let l = entry(
        AuditTier::Locus,
        1000,
        ROW_A,
        "adjective.state",
        UnifiedAuditValue::Bitmap(0x01),
        UnifiedAuditVerb::Capture,
    );
    let r = entry(
        AuditTier::Rag,
        1000,
        ROW_A,
        "adjective.state",
        UnifiedAuditValue::Bitmap(0x01),
        UnifiedAuditVerb::Capture,
    );
    assert_ne!(l.id, r.id);
}
