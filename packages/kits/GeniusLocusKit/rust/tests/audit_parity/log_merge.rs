// codechi:test zit
//! The audit log as a CRDT: idempotent add, commutative idempotent merge.

use genius_locus_kit::audit::{AuditTier, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};

use super::support::{entry, ROW_A, ROW_B};

#[test]
fn add_is_idempotent() {
    let mut log = UnifiedAuditLog::new();
    let e = entry(
        AuditTier::Locus,
        1,
        ROW_A,
        "f",
        UnifiedAuditValue::Integer(1),
        UnifiedAuditVerb::Capture,
    );
    log.add(e.clone());
    log.add(e.clone());
    log.add(e);
    assert_eq!(log.count(), 1);
}

#[test]
fn merge_is_commutative_and_idempotent() {
    let e1 = entry(
        AuditTier::Locus,
        1,
        ROW_A,
        "f",
        UnifiedAuditValue::Integer(1),
        UnifiedAuditVerb::Capture,
    );
    let e2 = entry(
        AuditTier::Rag,
        2,
        ROW_B,
        "g",
        UnifiedAuditValue::Integer(2),
        UnifiedAuditVerb::Capture,
    );
    let e3 = entry(
        AuditTier::Locus,
        3,
        ROW_A,
        "f",
        UnifiedAuditValue::Integer(3),
        UnifiedAuditVerb::Mutate,
    );

    let a = UnifiedAuditLog::with_entries([e1.clone(), e2.clone()]);
    let b = UnifiedAuditLog::with_entries([e2.clone(), e3.clone()]);

    let mut a_plus_b = a.clone();
    a_plus_b.merge(&b);
    let mut b_plus_a = b.clone();
    b_plus_a.merge(&a);
    assert_eq!(a_plus_b, b_plus_a);

    let mut a2 = a;
    a2.merge(&b);
    a2.merge(&b);
    assert_eq!(a2.count(), 3);
}
