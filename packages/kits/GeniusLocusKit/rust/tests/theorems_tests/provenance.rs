// codechi:test zit
// Theorem 8: first-class memory provenance.

use genius_locus_kit::audit::{AuditProjectionFold, EntryUUID, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};

use super::support::{entry, row};

// MARK: - Theorem 8: First-class memory provenance

/// Same bit assignment as the Swift fixture so the conformance audit
/// can compare the two implementations against the same input.
const CONFIRMED_BIT: u64 = 0x1;

#[test]
fn theorem_8_provenance_confirmed_bit_selects_exactly_confirmed_rows() {
    let mut log = UnifiedAuditLog::new();
    let mut confirmed_rows: Vec<EntryUUID> = Vec::new();
    let mut unconfirmed_rows: Vec<EntryUUID> = Vec::new();

    // Ten unconfirmed observations.
    for i in 0..10u16 {
        let r = row(i);
        unconfirmed_rows.push(r);
        log.add(entry(
            (i as i64) + 1,
            UnifiedAuditVerb::Capture,
            r,
            "provenance.bits",
            UnifiedAuditValue::Bitmap(0),
        ));
    }
    // Ten user-confirmed directives — capture clear, mutate sets the
    // confirmed bit.
    for i in 0..10u16 {
        let r = row(100 + i);
        confirmed_rows.push(r);
        log.add(entry(
            100 + (i as i64) * 2,
            UnifiedAuditVerb::Capture,
            r,
            "provenance.bits",
            UnifiedAuditValue::Bitmap(0),
        ));
        log.add(entry(
            100 + (i as i64) * 2 + 1,
            UnifiedAuditVerb::Mutate,
            r,
            "provenance.bits",
            UnifiedAuditValue::Bitmap(CONFIRMED_BIT),
        ));
    }

    let projection = AuditProjectionFold::project(&log);
    let live: Vec<_> = projection
        .rows
        .values()
        .filter(|r| !r.withdrawn && !r.expunged)
        .collect();
    assert_eq!(live.len(), 20);

    let confirmed: Vec<_> = live
        .iter()
        .filter(|row| match row.fields.get("provenance.bits") {
            Some(UnifiedAuditValue::Bitmap(bits)) => (bits & CONFIRMED_BIT) != 0,
            _ => false,
        })
        .collect();
    assert_eq!(
        confirmed.len(),
        10,
        "exactly the ten confirmed rows match the bitmap predicate"
    );

    let confirmed_ids: std::collections::BTreeSet<_> = confirmed.iter().map(|r| r.row_id).collect();
    let expected_confirmed: std::collections::BTreeSet<_> =
        confirmed_rows.iter().copied().collect();
    assert_eq!(confirmed_ids, expected_confirmed);

    let unconfirmed: Vec<_> = live
        .iter()
        .filter(|row| match row.fields.get("provenance.bits") {
            Some(UnifiedAuditValue::Bitmap(bits)) => (bits & CONFIRMED_BIT) == 0,
            _ => true,
        })
        .collect();
    assert_eq!(unconfirmed.len(), 10);

    let unconfirmed_ids: std::collections::BTreeSet<_> =
        unconfirmed.iter().map(|r| r.row_id).collect();
    let expected_unconfirmed: std::collections::BTreeSet<_> =
        unconfirmed_rows.iter().copied().collect();
    assert_eq!(unconfirmed_ids, expected_unconfirmed);
}
