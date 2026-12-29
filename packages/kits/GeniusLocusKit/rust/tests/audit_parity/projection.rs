// codechi:test zit
//! The projection fold: replicas converge across tiers, whatever the
//! arrival order.

use genius_locus_kit::audit::{
    AuditProjectionFold, AuditTier, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb,
};

use super::support::{entry, ROW_A, ROW_B};

#[test]
fn cross_tier_convergence() {
    // Mirrors `crossTierConvergence` in the Swift suite (UnifiedAuditLogTests.swift).
    let locus_cap_a = entry(
        AuditTier::Locus,
        10,
        ROW_A,
        "adjective.state",
        UnifiedAuditValue::Bitmap(0b0001),
        UnifiedAuditVerb::Capture,
    );
    let rag_cap_b = entry(
        AuditTier::Rag,
        20,
        ROW_B,
        "chunk.tokens",
        UnifiedAuditValue::Integer(512),
        UnifiedAuditVerb::Capture,
    );
    let rag_mut_b = entry(
        AuditTier::Rag,
        30,
        ROW_B,
        "chunk.tokens",
        UnifiedAuditValue::Integer(384),
        UnifiedAuditVerb::Mutate,
    );
    let locus_mut_a = entry(
        AuditTier::Locus,
        25,
        ROW_A,
        "adjective.state",
        UnifiedAuditValue::Bitmap(0b0011),
        UnifiedAuditVerb::Mutate,
    );

    let mut r1 = UnifiedAuditLog::new();
    r1.add(locus_cap_a.clone());
    r1.add(rag_cap_b.clone());
    r1.add(rag_mut_b);
    let mut r2 = UnifiedAuditLog::new();
    r2.add(locus_cap_a);
    r2.add(locus_mut_a);
    r2.add(rag_cap_b);

    r1.merge(&r2);
    r2.merge(&r1);

    let p1 = AuditProjectionFold::project(&r1);
    let p2 = AuditProjectionFold::project(&r2);
    assert_eq!(p1, p2);

    let locus_row = p1.row(AuditTier::Locus, ROW_A).expect("locus row");
    assert_eq!(
        locus_row.fields.get("adjective.state"),
        Some(&UnifiedAuditValue::Bitmap(0b0011))
    );
    assert_eq!(locus_row.last_verb, UnifiedAuditVerb::Mutate);

    let rag_row = p1.row(AuditTier::Rag, ROW_B).expect("rag row");
    assert_eq!(
        rag_row.fields.get("chunk.tokens"),
        Some(&UnifiedAuditValue::Integer(384))
    );
    assert_eq!(rag_row.last_verb, UnifiedAuditVerb::Mutate);
}

#[test]
fn projection_independent_of_arrival_order() {
    let events = vec![
        entry(
            AuditTier::Locus,
            10,
            ROW_A,
            "f",
            UnifiedAuditValue::Integer(1),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Rag,
            20,
            ROW_B,
            "g",
            UnifiedAuditValue::Integer(2),
            UnifiedAuditVerb::Capture,
        ),
        entry(
            AuditTier::Locus,
            30,
            ROW_A,
            "f",
            UnifiedAuditValue::Integer(3),
            UnifiedAuditVerb::Mutate,
        ),
        entry(
            AuditTier::Rag,
            40,
            ROW_B,
            "g",
            UnifiedAuditValue::Integer(4),
            UnifiedAuditVerb::Mutate,
        ),
    ];
    let p1 = AuditProjectionFold::project(&UnifiedAuditLog::with_entries(events.clone()));
    let mut reversed = events.clone();
    reversed.reverse();
    let p2 = AuditProjectionFold::project(&UnifiedAuditLog::with_entries(reversed));
    let shuffled = vec![
        events[2].clone(),
        events[0].clone(),
        events[3].clone(),
        events[1].clone(),
    ];
    let p3 = AuditProjectionFold::project(&UnifiedAuditLog::with_entries(shuffled));
    assert_eq!(p1, p2);
    assert_eq!(p2, p3);
}
