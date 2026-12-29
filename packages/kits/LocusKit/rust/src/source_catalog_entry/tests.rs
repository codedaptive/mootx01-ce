// codechi:test zit
use super::*;
use crate::estate_types::LatticeAnchor;

fn sample() -> SourceCatalogEntry {
    SourceCatalogEntry::new(
        "src-1",
        SourceKind::User,
        "https://example.com",
        LatticeAnchor::udc("004"),
        1_700_000_000,
        "cataloger",
    )
}

#[test]
fn source_kind_round_trips_every_case() {
    for kind in [
        SourceKind::User,
        SourceKind::Federation,
        SourceKind::HouseholdPairing,
        SourceKind::FleetPairing,
        SourceKind::TierInheritance,
        SourceKind::PairedEstate,
    ] {
        assert_eq!(SourceKind::from_raw(kind.raw_value()), kind);
    }
}

#[test]
fn source_kind_unrecognised_raw_falls_back_to_user() {
    assert_eq!(SourceKind::from_raw(6), SourceKind::User);
    assert_eq!(SourceKind::from_raw(-1), SourceKind::User);
    assert_eq!(SourceKind::from_raw(99), SourceKind::User);
}

#[test]
fn fields_round_trip() {
    let e = sample();
    assert_eq!(e.id, "src-1");
    assert_eq!(e.kind, SourceKind::User);
    assert_eq!(e.handle, "https://example.com");
    assert_eq!(e.lattice_anchor.udc_code, "004");
    assert_eq!(e.first_seen, 1_700_000_000);
    assert_eq!(e.added_by, "cataloger");
}

#[test]
fn equality_includes_every_field() {
    let a = sample();
    let mut b = sample();
    assert_eq!(a, b);
    b.handle = "https://other.example".to_string();
    assert_ne!(a, b);
}
