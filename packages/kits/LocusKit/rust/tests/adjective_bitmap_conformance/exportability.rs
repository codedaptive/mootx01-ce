// codechi:test zit
//! The AdjectiveExportability axis against the cookbook §2.8 verification table.
//!
//! AdjectiveExportability (cookbook §2.3 / §2.8 rows 15-16)

use locus_kit::adjectives::AdjectiveExportability;

const EXPORTABILITY_TABLE: &[(AdjectiveExportability, i64, usize)] = &[
    (AdjectiveExportability::Private, 0, 15),
    (AdjectiveExportability::Public, 32, 16),
];

#[test]
fn adjective_exportability_raw_values_match_verification_table() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(exp, expected, row) in EXPORTABILITY_TABLE {
        if exp.raw_value() != expected {
            mismatches.push(format!(
                "§2.8 row {}: AdjectiveExportability::{:?} expected raw={}, got {}",
                row,
                exp,
                expected,
                exp.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "AdjectiveExportability diverges from cookbook §2.8:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn adjective_exportability_field_position() {
    for &(exp, expected, row) in EXPORTABILITY_TABLE {
        let bitmap: i64 = expected << 12;
        let extracted = (bitmap >> 12) & 0x3F;
        assert_eq!(
            AdjectiveExportability::from_raw(extracted),
            exp,
            "§2.8 row {}: bitmap={} should decode to {:?}",
            row,
            bitmap,
            exp
        );
    }
}
