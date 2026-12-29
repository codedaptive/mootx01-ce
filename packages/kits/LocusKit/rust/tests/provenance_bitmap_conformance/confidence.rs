// codechi:test zit
//! Confidence (cookbook §2.5 bits 24-29).

use locus_kit::provenance::Confidence;

// ============================================================
// Confidence (cookbook §2.5 bits 24-29, scale-gapped)
// ============================================================

const CONFIDENCE_TABLE: &[(Confidence, i64)] = &[
    (Confidence::Null, 0),
    (Confidence::Low, 16),
    (Confidence::Medium, 32),
    (Confidence::High, 48),
    (Confidence::Verified, 56),
];

#[test]
fn confidence_raw_values_scale_gapped_per_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(confidence, expected) in CONFIDENCE_TABLE {
        if confidence.raw_value() != expected {
            mismatches.push(format!(
                "Confidence::{:?} expected raw={}, got {}",
                confidence,
                expected,
                confidence.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "Confidence diverges from cookbook §2.5:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn confidence_field_position_bits_24_29() {
    for &(confidence, expected) in CONFIDENCE_TABLE {
        let bitmap: i64 = expected << 24;
        let extracted = (bitmap >> 24) & 0x3F;
        assert_eq!(
            Confidence::from_raw(extracted),
            confidence,
            "provenance={} ({} << 24) should decode to {:?}",
            bitmap,
            expected,
            confidence
        );
    }
}
