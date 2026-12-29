// codechi:test zit
use super::support::*;

#[test]
fn reanchor_empty_args_returns_invalid_content() {
    // Belt-and-suspenders guard: all of to_room, to_wing, and to_lattice nil.
    let estate = make_estate();
    let err = estate.reanchor_at("id", None, None, None, 1_700_000_002_000).unwrap_err();
    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

#[test]
fn reanchor_nonexistent_row_returns_not_found() {
    let estate = make_estate();
    let err = estate
        .reanchor_at(
            "cccccccc-cccc-4ccc-8ccc-cccccccccccc",
            Some("new-room"),
            None,
            None,
            1_700_000_002_000,
        )
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}

#[test]
fn reanchor_to_new_room_updates_room() {
    let estate = make_estate();
    let d = basic_capture(&estate, "content", "original-room");
    estate.reanchor_at(&d.id, Some("new-room"), None, None, 1_700_000_002_000).unwrap();
    let updated = estate.store.get_drawer(&d.id).unwrap().unwrap();
    // room resolved from node tree via parent_node_id.
    let names = estate.store.resolve_node_names(&[updated.parent_node_id.clone()]).unwrap();
    let (_, room) = names.get(&updated.parent_node_id).expect("room node must resolve");
    assert_eq!(room, "new-room");
    // Bitmaps unchanged.
    assert_eq!(updated.adjective_bitmap, d.adjective_bitmap);
    assert_eq!(updated.operational_bitmap, d.operational_bitmap);
    assert_eq!(updated.provenance, d.provenance);
}

#[test]
fn reanchor_to_new_lattice_updates_udc() {
    let estate = make_estate();
    let d = basic_capture(&estate, "content", "room-x");
    estate
        .reanchor_at(&d.id, None, None, Some(LatticeAnchor::udc("003.000")), 1_700_000_002_000)
        .unwrap();
    let updated = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(updated.udc_code, "003.000");
    // Bitmaps unchanged.
    assert_eq!(updated.adjective_bitmap, d.adjective_bitmap);
    assert_eq!(updated.operational_bitmap, d.operational_bitmap);
    assert_eq!(updated.provenance, d.provenance);
}
