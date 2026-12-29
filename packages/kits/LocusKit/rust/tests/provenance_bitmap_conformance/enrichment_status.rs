// codechi:test zit
//! EnrichmentStatus (cookbook §2.5 bits 36-41).

use locus_kit::provenance::EnrichmentStatus;

// ============================================================
// EnrichmentStatus (cookbook §2.5 bits 36-41)
// ============================================================

const ENRICHMENT_TABLE: &[(EnrichmentStatus, i64)] = &[
    (EnrichmentStatus::None, 0),
    (EnrichmentStatus::QidPending, 1),
    (EnrichmentStatus::QidCompleted, 2),
    (EnrichmentStatus::ClosureCached, 3),
    (EnrichmentStatus::QidProposed, 4),
];

#[test]
fn enrichment_status_raw_values_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(enrichment, expected) in ENRICHMENT_TABLE {
        if enrichment.raw_value() != expected {
            mismatches.push(format!(
                "EnrichmentStatus::{:?} expected raw={}, got {}",
                enrichment,
                expected,
                enrichment.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "EnrichmentStatus diverges from cookbook §2.5:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn enrichment_status_field_position_bits_36_41() {
    for &(enrichment, expected) in ENRICHMENT_TABLE {
        let bitmap: i64 = expected << 36;
        let extracted = (bitmap >> 36) & 0x3F;
        assert_eq!(
            EnrichmentStatus::from_raw(extracted),
            enrichment,
            "provenance={} ({} << 36) should decode to {:?}",
            bitmap,
            expected,
            enrichment
        );
    }
}
