// codechi:test zit
//! The Trust axis against the cookbook §2.8 verification table.
//!
//! Trust (cookbook §2.3 / §2.8 rows 17-23)

use locus_kit::adjectives::Trust;

const TRUST_TABLE: &[(Trust, i64, usize)] = &[
    (Trust::Verbatim, 0, 17),
    (Trust::Observed, 1, 18),
    (Trust::Imported, 2, 19),
    (Trust::Canonical, 3, 20),
    (Trust::Derived, 4, 21),
    (Trust::Proposed, 5, 22),
    (Trust::Ambient, 6, 23), // cookbook §2.3
];

#[test]
fn trust_raw_values_match_verification_table() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(trust, expected, row) in TRUST_TABLE {
        if trust.raw_value() != expected {
            mismatches.push(format!(
                "§2.8 row {}: Trust::{:?} expected raw={}, got {}",
                row,
                trust,
                expected,
                trust.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "Trust diverges from cookbook §2.8:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn trust_field_position() {
    for &(trust, expected, row) in TRUST_TABLE {
        let bitmap: i64 = expected << 18;
        let extracted = (bitmap >> 18) & 0x3F;
        assert_eq!(
            Trust::from_raw(extracted),
            trust,
            "§2.8 row {}: bitmap={} should decode to {:?}",
            row,
            bitmap,
            trust
        );
    }
}
