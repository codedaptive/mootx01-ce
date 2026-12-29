// codechi:test zit
// Theorem 7: first-class memory corrections.

use genius_locus_kit::audit::{AuditProjectionFold, AuditTier, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};

use super::support::{entry, hlc, row};

// MARK: - Theorem 7: First-class memory corrections

#[test]
fn theorem_7_first_class_corrections_four_version_lifecycle() {
    let target = row(1);
    let mut log = UnifiedAuditLog::new();

    log.add(entry(
        1,
        UnifiedAuditVerb::Capture,
        target,
        "provenance",
        UnifiedAuditValue::StringValue("captured".to_string()),
    ));
    log.add(entry(
        2,
        UnifiedAuditVerb::Mutate,
        target,
        "provenance",
        UnifiedAuditValue::StringValue("user-confirmed".to_string()),
    ));
    log.add(entry(
        3,
        UnifiedAuditVerb::Mutate,
        target,
        "provenance",
        UnifiedAuditValue::StringValue("user-corrected".to_string()),
    ));
    log.add(entry(
        4,
        UnifiedAuditVerb::Mutate,
        target,
        "provenance",
        UnifiedAuditValue::StringValue("agent-contested".to_string()),
    ));

    assert_eq!(log.count(), 4);
    assert_eq!(log.entries_for_row(target, AuditTier::Locus).len(), 4);

    let current = AuditProjectionFold::project(&log);
    assert_eq!(
        current
            .row(AuditTier::Locus, target)
            .and_then(|r| r.fields.get("provenance"))
            .cloned(),
        Some(UnifiedAuditValue::StringValue(
            "agent-contested".to_string()
        ))
    );

    let expected = [
        (1i64, "captured"),
        (2, "user-confirmed"),
        (3, "user-corrected"),
        (4, "agent-contested"),
    ];
    for (step, label) in expected {
        let snap = AuditProjectionFold::project_as_of(&log, hlc(step));
        assert_eq!(
            snap.row(AuditTier::Locus, target)
                .and_then(|r| r.fields.get("provenance"))
                .cloned(),
            Some(UnifiedAuditValue::StringValue(label.to_string())),
            "asOf step {} should read '{}'",
            step,
            label
        );
    }

    let verbs: Vec<_> = log
        .entries_for_row(target, AuditTier::Locus)
        .iter()
        .map(|e| e.verb)
        .collect();
    assert_eq!(
        verbs,
        vec![
            UnifiedAuditVerb::Capture,
            UnifiedAuditVerb::Mutate,
            UnifiedAuditVerb::Mutate,
            UnifiedAuditVerb::Mutate,
        ]
    );
}
