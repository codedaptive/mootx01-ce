// codechi:test zit
use crate::provenance::SourceType;

// --- SourceType raw values (cookbook §2.5 bits 0-5) ---

#[test]
fn source_type_raw_values() {
    assert_eq!(SourceType::User.raw_value(), 0);
    assert_eq!(SourceType::Observed.raw_value(), 1);
    assert_eq!(SourceType::Imported.raw_value(), 2);
    assert_eq!(SourceType::Canonical.raw_value(), 3);
    assert_eq!(SourceType::Derived.raw_value(), 4);
    assert_eq!(SourceType::FederationAggregate.raw_value(), 5);
    assert_eq!(SourceType::TierAggregate.raw_value(), 6);
    assert_eq!(SourceType::PairedEstate.raw_value(), 7);
    assert_eq!(SourceType::Ambient.raw_value(), 8);
    assert_eq!(SourceType::Actuator.raw_value(), 9);
}

#[test]
fn source_type_roundtrip_10_cases() {
    for v in 0i64..=9 {
        assert_eq!(SourceType::from_raw(v).raw_value(), v);
    }
}

#[test]
fn source_type_reserved_falls_back_to_user() {
    // Raws 10–63 are reserved per cookbook §2.5.
    assert_eq!(SourceType::from_raw(10), SourceType::User);
    assert_eq!(SourceType::from_raw(63), SourceType::User);
    assert_eq!(SourceType::from_raw(-1), SourceType::User);
}
