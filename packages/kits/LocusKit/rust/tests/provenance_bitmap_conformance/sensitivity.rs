// codechi:test zit
//! Sensitivity (cookbook §2.5 bits 30-35).

use locus_kit::provenance::Sensitivity;

// ============================================================
// Sensitivity (cookbook §2.5 bits 30-35, scale-gapped, mirrors adjective)
// ============================================================

const SENSITIVITY_TABLE: &[(Sensitivity, i64)] = &[
    (Sensitivity::Normal, 0),
    (Sensitivity::Elevated, 16),
    (Sensitivity::Restricted, 32),
    (Sensitivity::Secret, 48),
];

#[test]
fn sensitivity_raw_values_mirror_adjective_per_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(sensitivity, expected) in SENSITIVITY_TABLE {
        if sensitivity.raw_value() != expected {
            mismatches.push(format!(
                "Sensitivity::{:?} expected raw={}, got {}",
                sensitivity,
                expected,
                sensitivity.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "Sensitivity diverges from cookbook §2.5:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn sensitivity_field_position_bits_30_35() {
    for &(sensitivity, expected) in SENSITIVITY_TABLE {
        let bitmap: i64 = expected << 30;
        let extracted = (bitmap >> 30) & 0x3F;
        assert_eq!(
            Sensitivity::from_raw(extracted),
            sensitivity,
            "provenance={} ({} << 30) should decode to {:?}",
            bitmap,
            expected,
            sensitivity
        );
    }
}
