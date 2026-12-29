// codechi:test zit
use super::*;
use crate::estate_types::LatticeAnchor;

fn sample() -> Association {
    Association::new(
        "a-1".to_string(),
        "wing_owner".to_string(),
        "kitchen".to_string(),
        "wing_owner".to_string(),
        "pantry".to_string(),
        "co-recalled".to_string(),
        LatticeAnchor::udc("547"),
        "dreaming".to_string(),
        1_700_000_000,
    )
}

#[test]
fn defaults_match_swift_initializer() {
    let a = sample();
    assert_eq!(a.adjective_bitmap, 0);
    assert_eq!(a.operational_bitmap, 0);
    assert_eq!(a.provenance_bitmap, 0);
    assert_eq!(a.source_drawer_id, None);
    assert_eq!(a.target_drawer_id, None);
    assert_eq!(a.tombstoned_at, None);
    assert_eq!(a.removed_by_batch, None);
}

#[test]
fn lattice_anchor_round_trips() {
    let a = sample();
    assert_eq!(a.lattice_anchor.udc_code, "547");
}

#[test]
fn fields_round_trip() {
    let mut a = sample();
    a.adjective_bitmap = 42;
    a.operational_bitmap = 17;
    a.provenance_bitmap = 99;
    a.source_drawer_id = Some("d-1".to_string());
    a.target_drawer_id = Some("d-2".to_string());
    a.tombstoned_at = Some(1_700_001_000);
    a.removed_by_batch = Some("batch-1".to_string());

    let cloned = a.clone();
    assert_eq!(cloned, a);
}

#[test]
fn equality_includes_every_field() {
    let a1 = sample();
    let mut a2 = sample();
    assert_eq!(a1, a2);
    a2.target_room = "cellar".to_string();
    assert_ne!(a1, a2);
}
