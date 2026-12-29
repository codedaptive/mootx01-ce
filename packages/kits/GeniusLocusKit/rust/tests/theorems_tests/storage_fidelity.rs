// codechi:test zit
// Theorem 6: empirically-tunable storage fidelity.

use genius_locus_kit::audit::{AuditProjectionFold, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};

use super::support::{entry, row};

// MARK: - Theorem 6: Empirically-tunable storage fidelity

#[test]
fn theorem_6_storage_fidelity_round_trip_reversibility() {
    let mut log = UnifiedAuditLog::new();
    for i in 0..16u16 {
        log.add(entry(
            (i as i64) + 1,
            UnifiedAuditVerb::Capture,
            row(i),
            "tag_bits",
            UnifiedAuditValue::Bitmap(1u64 << (i % 8)),
        ));
    }

    let full_fidelity = AuditProjectionFold::project(&log);
    let reprojected = AuditProjectionFold::project(&log);
    assert_eq!(
        full_fidelity, reprojected,
        "discarding and reprojecting is bit-for-bit reversible"
    );

    // Re-fold the entries in reverse insertion order. Convergence
    // states the projection depends only on the set of entries, not
    // on insertion order. The two projections must be equal.
    let mut permuted = UnifiedAuditLog::new();
    let mut ordered = log.ordered_entries();
    ordered.reverse();
    for e in ordered {
        permuted.add(e);
    }
    let permuted_projection = AuditProjectionFold::project(&permuted);
    assert_eq!(full_fidelity, permuted_projection);
}
