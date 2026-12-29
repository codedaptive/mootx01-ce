// codechi:test zit
//! The AdjectiveSensitivity axis against the cookbook §2.8 verification table.
//!
//! AdjectiveSensitivity (cookbook §2.3 / §2.8 rows 11-14)

use locus_kit::adjectives::AdjectiveSensitivity;

const SENSITIVITY_TABLE: &[(AdjectiveSensitivity, i64, usize)] = &[
    (AdjectiveSensitivity::Normal, 0, 11),
    (AdjectiveSensitivity::Elevated, 16, 12),
    (AdjectiveSensitivity::Restricted, 32, 13),
    (AdjectiveSensitivity::Secret, 48, 14),
];

#[test]
fn adjective_sensitivity_raw_values_match_verification_table() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(sens, expected, row) in SENSITIVITY_TABLE {
        if sens.raw_value() != expected {
            mismatches.push(format!(
                "§2.8 row {}: AdjectiveSensitivity::{:?} expected raw={}, got {}",
                row,
                sens,
                expected,
                sens.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "AdjectiveSensitivity diverges from cookbook §2.8:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn adjective_sensitivity_field_position() {
    for &(sens, expected, row) in SENSITIVITY_TABLE {
        let bitmap: i64 = expected << 6;
        let extracted = (bitmap >> 6) & 0x3F;
        assert_eq!(
            AdjectiveSensitivity::from_raw(extracted),
            sens,
            "§2.8 row {}: bitmap={} should decode to {:?}",
            row,
            bitmap,
            sens
        );
    }
}
