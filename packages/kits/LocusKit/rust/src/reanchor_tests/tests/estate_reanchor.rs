// codechi:test zit
use super::support::{audit_event_count, basic_capture, make_estate, ID_ABSENT};
use crate::error::LocusKitError;
use crate::estate_types::LatticeAnchor;

// -----------------------------------------------------------------------
// Estate::reanchor_at — verb wrapper
// -----------------------------------------------------------------------

#[test]
fn estate_reanchor_empty_args_returns_invalid_content() {
    let estate = make_estate();
    let d = basic_capture(&estate, "empty guard", "room-a", "000");
    let err = estate.reanchor_at(&d.id, None, None, None, 1_700_000_500).unwrap_err();
    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

#[test]
fn estate_reanchor_nonexistent_row_returns_not_found() {
    let estate = make_estate();
    let err = estate
        .reanchor_at(ID_ABSENT, Some("new-room"), None, None, 1_700_000_500)
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}

#[test]
fn estate_reanchor_to_room_updates_room() {
    let estate = make_estate();
    let d = basic_capture(&estate, "room move via estate", "original-room", "000");

    estate.reanchor_at(&d.id, Some("moved-room"), None, None, 1_700_000_500).unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    // room resolved from node tree via parent_node_id.
    let names = estate.store.resolve_node_names(&[after.parent_node_id.clone()]).unwrap();
    let (_, room) = names.get(&after.parent_node_id).expect("room node must resolve");
    assert_eq!(room, "moved-room");
}

#[test]
fn estate_reanchor_to_lattice_updates_anchor() {
    let estate = make_estate();
    let d = basic_capture(&estate, "lattice via estate", "room-x", "000");

    estate
        .reanchor_at(&d.id, None, None, Some(LatticeAnchor::udc("003.000")), 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.udc_code, "003.000");
}

#[test]
fn estate_reanchor_bitmaps_preserved() {
    let estate = make_estate();
    let d = basic_capture(&estate, "bitmaps via estate", "room-a", "000");
    let before_adj = d.adjective_bitmap;
    let before_op = d.operational_bitmap;
    let before_prov = d.provenance;

    estate.reanchor_at(&d.id, Some("new-room"), None, None, 1_700_000_500).unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap, before_adj);
    assert_eq!(after.operational_bitmap, before_op);
    assert_eq!(after.provenance, before_prov);
}

#[test]
fn estate_reanchor_audit_entry_written() {
    let estate = make_estate();
    let d = basic_capture(&estate, "audit via estate", "room-a", "000");
    let count_before = audit_event_count(estate.store.as_ref(), &d.id);
    assert_eq!(count_before, 1); // genesis

    estate
        .reanchor_at(&d.id, Some("audit-moved-room"), None, None, 1_700_000_500)
        .unwrap();

    let count_after = audit_event_count(estate.store.as_ref(), &d.id);
    assert_eq!(count_after, 2); // genesis + reanchor
}

#[test]
fn estate_reanchor_both_room_and_lattice() {
    let estate = make_estate();
    let d = basic_capture(&estate, "both fields via estate", "room-a", "100");

    estate
        .reanchor_at(&d.id, Some("room-b"), None, Some(LatticeAnchor::udc("200")), 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    // room resolved from node tree via parent_node_id.
    let names = estate.store.resolve_node_names(&[after.parent_node_id.clone()]).unwrap();
    let (_, room) = names.get(&after.parent_node_id).expect("room node must resolve");
    assert_eq!(room, "room-b");
    assert_eq!(after.udc_code, "200");
}

#[test]
fn estate_reanchor_to_wing_updates_wing() {
    // Reanchor must update the wing when to_wing is supplied.
    // wing/room resolved from node tree via parent_node_id.
    let estate = make_estate();
    let d = basic_capture(&estate, "wing move via estate", "origin-room", "000");
    let original_names = estate.store.resolve_node_names(&[d.parent_node_id.clone()]).unwrap();
    let (original_wing, _) = original_names.get(&d.parent_node_id).expect("must resolve");
    let original_wing = original_wing.clone();

    estate
        .reanchor_at(&d.id, Some("target-room"), Some("TargetWing"), None, 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    let after_names = estate.store.resolve_node_names(&[after.parent_node_id.clone()]).unwrap();
    let (wing, room) = after_names.get(&after.parent_node_id).expect("must resolve");
    assert_eq!(wing, "TargetWing", "wing must be updated by reanchor");
    assert_eq!(room, "target-room", "room must also be updated");
    assert_ne!(wing, &original_wing, "wing must differ from original");
}
