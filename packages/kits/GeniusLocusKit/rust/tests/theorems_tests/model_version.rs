// codechi:test zit
// Theorem 4: graceful degradation under model versioning.

use genius_locus_kit::audit::{AuditProjectionFold, AuditTier, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};

use super::support::{entry, hlc, row};

// MARK: - Theorem 4: Graceful degradation under model versioning

#[test]
fn theorem_4_model_version_upgrade_preserves_every_transition() {
    let row_a = row(1);
    let row_b = row(2);
    let row_c = row(3);
    let mut log = UnifiedAuditLog::new();

    log.add(entry(
        1,
        UnifiedAuditVerb::Capture,
        row_a,
        "provenance.model_version",
        UnifiedAuditValue::StringValue("v1".to_string()),
    ));
    log.add(entry(
        2,
        UnifiedAuditVerb::Capture,
        row_b,
        "provenance.model_version",
        UnifiedAuditValue::StringValue("v1".to_string()),
    ));
    log.add(entry(
        3,
        UnifiedAuditVerb::Capture,
        row_c,
        "provenance.model_version",
        UnifiedAuditValue::StringValue("v1".to_string()),
    ));

    log.add(entry(
        10,
        UnifiedAuditVerb::Migrate,
        row_a,
        "provenance.model_version",
        UnifiedAuditValue::StringValue("v2".to_string()),
    ));
    log.add(entry(
        11,
        UnifiedAuditVerb::Migrate,
        row_b,
        "provenance.model_version",
        UnifiedAuditValue::StringValue("v2".to_string()),
    ));
    log.add(entry(
        12,
        UnifiedAuditVerb::Migrate,
        row_c,
        "provenance.model_version",
        UnifiedAuditValue::StringValue("v2".to_string()),
    ));

    let pre = AuditProjectionFold::project_as_of(&log, hlc(9));
    for r in [row_a, row_b, row_c] {
        let proj = pre
            .row(AuditTier::Locus, r)
            .expect("row present pre-upgrade");
        assert_eq!(
            proj.fields.get("provenance.model_version"),
            Some(&UnifiedAuditValue::StringValue("v1".to_string()))
        );
    }

    let mid = AuditProjectionFold::project_as_of(&log, hlc(10));
    assert_eq!(
        mid.row(AuditTier::Locus, row_a)
            .and_then(|r| r.fields.get("provenance.model_version"))
            .cloned(),
        Some(UnifiedAuditValue::StringValue("v2".to_string()))
    );
    assert_eq!(
        mid.row(AuditTier::Locus, row_b)
            .and_then(|r| r.fields.get("provenance.model_version"))
            .cloned(),
        Some(UnifiedAuditValue::StringValue("v1".to_string()))
    );
    assert_eq!(
        mid.row(AuditTier::Locus, row_c)
            .and_then(|r| r.fields.get("provenance.model_version"))
            .cloned(),
        Some(UnifiedAuditValue::StringValue("v1".to_string()))
    );

    let post = AuditProjectionFold::project(&log);
    for r in [row_a, row_b, row_c] {
        let proj = post
            .row(AuditTier::Locus, r)
            .expect("row present post-upgrade");
        assert_eq!(
            proj.fields.get("provenance.model_version"),
            Some(&UnifiedAuditValue::StringValue("v2".to_string()))
        );
    }

    // Audit log preserves every transition regardless of the asOf cut.
    assert_eq!(log.count(), 6);
    for r in [row_a, row_b, row_c] {
        let entries = log.entries_for_row(r, AuditTier::Locus);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries.iter().map(|e| e.verb).collect::<Vec<_>>(),
            vec![UnifiedAuditVerb::Capture, UnifiedAuditVerb::Migrate]
        );
    }
}
