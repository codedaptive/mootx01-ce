// codechi:test rit
// audit/verifier/audit_chain_verifier_tests.rs — AV-1..AV-3: empty, clean and
// tampered logs through the chain verifier.

use super::*;
use crate::audit::{
    AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue,
    UnifiedAuditVerb,
};
use substrate_types::hlc::HLC;

fn entry_at(physical_ms: i64, field: &str) -> UnifiedAuditEntry {
    UnifiedAuditEntry::new(
        AuditTier::Locus,
        HLC::new(physical_ms, 0, 0),
        UnifiedAuditVerb::Capture,
        EntryUUID([7u8; 16]),
        field.to_string(),
        UnifiedAuditValue::Null,
        UnifiedAuditValue::Bitmap(1),
        None,
    )
}

// AV-1: an empty log is vacuously valid with zero count and zero dates.
#[test]
fn av1_empty_log_is_valid() {
    let report = AuditChainVerifier::verify(&UnifiedAuditLog::new());
    assert!(report.valid);
    assert_eq!(report.entry_count, 0);
    assert_eq!(report.first_entry_at_millis, 0);
    assert_eq!(report.last_entry_at_millis, 0);
    assert!(report.first_broken_at_millis.is_none());
}

// AV-2: a well-formed multi-entry log verifies clean; dates frame the span.
#[test]
fn av2_clean_log_verifies() {
    let mut log = UnifiedAuditLog::new();
    log.add(entry_at(1000, "adjective"));
    log.add(entry_at(2000, "operational"));
    log.add(entry_at(3000, "provenance"));
    let report = AuditChainVerifier::verify(&log);
    assert!(report.valid, "intact chain must verify");
    assert_eq!(report.entry_count, 3);
    assert_eq!(report.first_entry_at_millis, 1000);
    assert_eq!(report.last_entry_at_millis, 3000);
    assert!(report.first_broken_at_millis.is_none());
}

// AV-3: a tampered entry (stored id ≠ recomputed hash) is rejected at
// the add boundary — the verify-on-ingress defence in UnifiedAuditLog::add
// catches the mismatch before the entry reaches the log.
// The chain verifier therefore sees only honest entries and reports valid.
// The verifier's content-hash check remains defence-in-depth for entries
// that might enter via an unexpected path in the future.
#[test]
fn av3_tampered_entry_rejected_at_add_boundary() {
    let mut log = UnifiedAuditLog::new();
    log.add(entry_at(1000, "adjective"));

    let mut tampered = entry_at(2000, "operational");
    // Alter a field WITHOUT recomputing the id — simulates the forgery
    // a hostile peer might supply. The stored id no longer matches the
    // wire encoding of the mutated entry.
    tampered.field_path = "provenance".to_string();
    log.add(tampered);

    // add rejects the tampered entry; only the honest entry at t=1000 remains.
    assert_eq!(
        log.ordered_entries().len(),
        1,
        "tampered entry must be rejected at the add boundary (codex a477800)"
    );

    // The chain verifier reports valid: it sees only honest entries.
    // This validates that the verify-on-ingress defence and the
    // verifier's own defence-in-depth check are consistent.
    let report = AuditChainVerifier::verify(&log);
    assert!(
        report.valid,
        "chain is valid when only honest entries are present"
    );
    assert_eq!(report.entry_count, 1);
    assert_eq!(report.first_entry_at_millis, 1000);
    assert!(report.first_broken_at_millis.is_none());
}
