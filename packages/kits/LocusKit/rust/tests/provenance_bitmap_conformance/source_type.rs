// codechi:test zit
//! SourceType (cookbook §2.5 bits 0-5).

use locus_kit::provenance::SourceType;

// ============================================================
// SourceType (cookbook §2.5 bits 0-5)
// ============================================================

const SOURCE_TYPE_TABLE: &[(SourceType, i64)] = &[
    (SourceType::User, 0),
    (SourceType::Observed, 1),
    (SourceType::Imported, 2),
    (SourceType::Canonical, 3),
    (SourceType::Derived, 4),
    (SourceType::FederationAggregate, 5),
    (SourceType::TierAggregate, 6),
    (SourceType::PairedEstate, 7),
    (SourceType::Ambient, 8),
    (SourceType::Actuator, 9),
];

#[test]
fn source_type_raw_values_match_cookbook() {
    let mut mismatches: Vec<String> = Vec::new();
    for &(source, expected) in SOURCE_TYPE_TABLE {
        if source.raw_value() != expected {
            mismatches.push(format!(
                "SourceType::{:?} expected raw={}, got {}",
                source,
                expected,
                source.raw_value()
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "SourceType diverges from cookbook §2.5:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn source_type_field_position_bits_0_5() {
    for &(source, expected) in SOURCE_TYPE_TABLE {
        let bitmap: i64 = expected; // bits 0-5
        let extracted = bitmap & 0x3F;
        assert_eq!(
            SourceType::from_raw(extracted),
            source,
            "provenance={} should decode to {:?}",
            bitmap,
            source
        );
    }
}
