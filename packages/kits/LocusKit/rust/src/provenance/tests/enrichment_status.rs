// codechi:test zit
use crate::provenance::EnrichmentStatus;

// --- EnrichmentStatus (cookbook §2.5 bits 36-41) ---

#[test]
fn enrichment_status_raw_values() {
    assert_eq!(EnrichmentStatus::None.raw_value(), 0);
    assert_eq!(EnrichmentStatus::QidPending.raw_value(), 1);
    assert_eq!(EnrichmentStatus::QidCompleted.raw_value(), 2);
    assert_eq!(EnrichmentStatus::ClosureCached.raw_value(), 3);
    assert_eq!(EnrichmentStatus::QidProposed.raw_value(), 4);
}

#[test]
fn enrichment_status_roundtrip_5_cases() {
    for v in 0i64..=4 {
        assert_eq!(EnrichmentStatus::from_raw(v).raw_value(), v);
    }
}

#[test]
fn enrichment_status_reserved_falls_back() {
    assert_eq!(EnrichmentStatus::from_raw(5), EnrichmentStatus::None);
    assert_eq!(EnrichmentStatus::from_raw(63), EnrichmentStatus::None);
}
