// codechi:test zit
use super::support::{open_store, sample, NOW};
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;
use crate::estate_types::LatticeAnchor;

#[test]
fn add_and_get_round_trip_every_field() {
    let store = open_store();
    let mut a = sample("a1", "room-a", "room-b", NOW);
    a.source_drawer_id = Some("d-src".to_string());
    a.target_drawer_id = Some("d-tgt".to_string());
    a.adjective_bitmap = 0x0001;
    a.operational_bitmap = 0x4_3211;
    a.provenance_bitmap = 0xABCD;
    store.add_association(&a).unwrap();
    let loaded = store.get_association("a1").unwrap();
    assert_eq!(loaded, Some(a));
}

#[test]
fn all_bitmaps_byte_identical() {
    let store = open_store();
    let mut a = sample("a1", "room-a", "room-b", NOW);
    a.adjective_bitmap = 0x0021;
    a.operational_bitmap = 0x5_8001;
    a.provenance_bitmap = 0xABCD;
    store.add_association(&a).unwrap();
    let loaded = store.get_association("a1").unwrap().unwrap();
    assert_eq!(loaded.adjective_bitmap, 0x0021);
    assert_eq!(loaded.operational_bitmap, 0x5_8001);
    assert_eq!(loaded.provenance_bitmap, 0xABCD);
}

#[test]
fn lattice_anchor_round_trips() {
    let store = open_store();
    let anchor = LatticeAnchor::new(
        "547",
        Some("54".to_string()),
        Some("Q11351".to_string()),
        Some("Q2329,Q11173".to_string()),
    );
    let mut a = sample("a1", "room-a", "room-b", NOW);
    a.lattice_anchor = anchor.clone();
    store.add_association(&a).unwrap();
    let loaded = store.get_association("a1").unwrap().unwrap();
    assert_eq!(loaded.lattice_anchor, anchor);
}

#[test]
fn lattice_anchor_required_rejects_empty() {
    let store = open_store();
    let mut a = sample("a1", "room-a", "room-b", NOW);
    a.lattice_anchor = LatticeAnchor::udc("");
    let err = store.add_association(&a).unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "got {:?}",
        err
    );
    // The rejected association must not have landed.
    assert_eq!(store.get_association("a1").unwrap(), None);
}

#[test]
fn table_isolation_does_not_touch_tunnels() {
    use crate::tunnel::Tunnel;
    let store = open_store();
    let t = Tunnel::new(
        "t-1".to_string(),
        "wing-a".to_string(),
        "room-a".to_string(),
        "wing-b".to_string(),
        "room-b".to_string(),
        "references".to_string(),
        "bilby".to_string(),
        NOW,
    );
    store.add_tunnel(&t).unwrap();
    store
        .add_association(&sample("a-iso", "room-a", "room-b", NOW))
        .unwrap();

    // Tunnel surface unaffected by the association write.
    assert_eq!(
        store
            .tunnels_from_wing_room("wing-a", "room-a")
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        store.associations_from("wing-a", "room-a").unwrap().len(),
        1
    );
    // And the association did not leak into the tunnel fetch.
    assert_eq!(store.get_tunnel("a-iso").unwrap(), None);
}
