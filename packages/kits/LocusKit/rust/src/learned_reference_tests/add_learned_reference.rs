// codechi:test zit
use super::support::{open_store, sample, NOW};
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;
use crate::estate_types::LatticeAnchor;

#[test]
fn add_and_get_round_trip_every_field() {
    let store = open_store();
    let mut r = sample("lr1", "cat-a", NOW);
    r.adjective_bitmap = 0x0001;
    r.operational_bitmap = 0x4_3018;
    r.provenance_bitmap = 0xABCD;
    store.add_learned_reference(&r).unwrap();
    let loaded = store.get_learned_reference("lr1").unwrap();
    assert_eq!(loaded, Some(r));
}

#[test]
fn all_bitmaps_byte_identical() {
    let store = open_store();
    let mut r = sample("lr1", "cat-a", NOW);
    r.adjective_bitmap = 0x0021;
    r.operational_bitmap = 0x5_8018;
    r.provenance_bitmap = 0xABCD;
    store.add_learned_reference(&r).unwrap();
    let loaded = store.get_learned_reference("lr1").unwrap().unwrap();
    assert_eq!(loaded.adjective_bitmap, 0x0021);
    assert_eq!(loaded.operational_bitmap, 0x5_8018);
    assert_eq!(loaded.provenance_bitmap, 0xABCD);
}

#[test]
fn lattice_anchor_round_trips() {
    let store = open_store();
    let anchor = LatticeAnchor::new(
        "004",
        Some("00".to_string()),
        Some("Q11366".to_string()),
        Some("Q2329,Q11173".to_string()),
    );
    let mut r = sample("lr1", "cat-a", NOW);
    r.lattice_anchor = anchor.clone();
    store.add_learned_reference(&r).unwrap();
    let loaded = store.get_learned_reference("lr1").unwrap().unwrap();
    assert_eq!(loaded.lattice_anchor, anchor);
}

#[test]
fn lattice_anchor_required_rejects_empty() {
    let store = open_store();
    let mut r = sample("lr1", "cat-a", NOW);
    r.lattice_anchor = LatticeAnchor::udc("");
    let err = store.add_learned_reference(&r).unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "got {:?}",
        err
    );
    // The rejected reference must not have landed.
    assert_eq!(store.get_learned_reference("lr1").unwrap(), None);
}

#[test]
fn content_fields_survive_round_trip() {
    let store = open_store();
    let mut r = sample("lr1", "catalog:wikipedia/en", NOW);
    r.handle = "https://en.wikipedia.org/wiki/Memory_palace#History".to_string();
    store.add_learned_reference(&r).unwrap();
    let loaded = store.get_learned_reference("lr1").unwrap().unwrap();
    assert_eq!(loaded.source_catalog_id, "catalog:wikipedia/en");
    assert_eq!(
        loaded.handle,
        "https://en.wikipedia.org/wiki/Memory_palace#History"
    );
}

#[test]
fn table_isolation_does_not_touch_associations() {
    use crate::association::Association;
    let store = open_store();
    let a = Association::new(
        "a-iso".to_string(),
        "wing-a".to_string(),
        "room-a".to_string(),
        "wing-b".to_string(),
        "room-b".to_string(),
        "co-recalled".to_string(),
        LatticeAnchor::udc("547"),
        "dreaming".to_string(),
        NOW,
    );
    store.add_association(&a).unwrap();
    store
        .add_learned_reference(&sample("lr-iso", "cat-a", NOW))
        .unwrap();

    // Association surface unaffected by the learned-reference write.
    assert_eq!(store.get_association("a-iso").unwrap(), Some(a));
    // The learned reference did not leak into the association fetch.
    assert_eq!(store.get_association("lr-iso").unwrap(), None);
    // And the association did not leak into the learned-reference fetch.
    assert_eq!(store.get_learned_reference("a-iso").unwrap(), None);
}
