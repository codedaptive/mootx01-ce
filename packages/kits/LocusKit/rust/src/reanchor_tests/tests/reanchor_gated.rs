// codechi:test zit
use super::support::{audit_event_count, basic_capture, make_estate, make_store, ID_ABSENT};
use crate::drawer_store::DrawerStore;
use crate::error::LocusKitError;
use crate::estate_types::LatticeAnchor;

// -----------------------------------------------------------------------
// DrawerStore::reanchor_gated — room move
// -----------------------------------------------------------------------

#[test]
fn reanchor_gated_room_move_updates_room() {
    let estate = make_estate();
    let d = basic_capture(&estate, "placement test", "room-original", "000.100");

    estate
        .store
        .reanchor_gated(&d.id, Some("room-new"), None, None, "test", None, 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    // room resolved from node tree via parent_node_id.
    let names = estate.store.resolve_node_names(&[after.parent_node_id.clone()]).unwrap();
    let (_, room) = names.get(&after.parent_node_id).expect("room node must resolve");
    assert_eq!(room, "room-new");
    // Lattice anchor unchanged.
    assert_eq!(after.udc_code, "000.100");
}

#[test]
fn reanchor_gated_room_move_bitmaps_unchanged() {
    let estate = make_estate();
    let d = basic_capture(&estate, "bitmap preserve", "room-orig", "000");
    let before_adj = d.adjective_bitmap;
    let before_op = d.operational_bitmap;
    let before_prov = d.provenance;

    estate
        .store
        .reanchor_gated(&d.id, Some("room-moved"), None, None, "test", None, 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap, before_adj);
    assert_eq!(after.operational_bitmap, before_op);
    assert_eq!(after.provenance, before_prov);
}

// -----------------------------------------------------------------------
// DrawerStore::reanchor_gated — lattice move
// -----------------------------------------------------------------------

#[test]
fn reanchor_gated_lattice_move_updates_anchor() {
    let estate = make_estate();
    let d = basic_capture(&estate, "lattice test", "room-x", "000");

    let new_anchor = LatticeAnchor {
        udc_code: "003.456".to_string(),
        udc_facets: Some("030".to_string()),
        wikidata_qid: Some("Q12345".to_string()),
        wikidata_qids_secondary: None,
    };
    estate
        .store
        .reanchor_gated(&d.id, None, None, Some(new_anchor), "test", None, 1_700_000_500)
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.udc_code, "003.456");
    assert_eq!(after.udc_facets.as_deref(), Some("030"));
    assert_eq!(after.wikidata_qid.as_deref(), Some("Q12345"));
    assert!(after.wikidata_qids_secondary.is_none());
    // Room unchanged — parent_node_id should be the same as before.
    assert_eq!(after.parent_node_id, d.parent_node_id);
}

#[test]
fn reanchor_gated_lattice_move_bitmaps_unchanged() {
    let estate = make_estate();
    let d = basic_capture(&estate, "lattice bitmap", "room-y", "001.000");
    let before_adj = d.adjective_bitmap;
    let before_op = d.operational_bitmap;
    let before_prov = d.provenance;

    estate
        .store
        .reanchor_gated(
            &d.id,
            None,
            None,
            Some(LatticeAnchor::udc("003.000")),
            "test",
            None,
            1_700_000_500,
        )
        .unwrap();

    let after = estate.store.get_drawer(&d.id).unwrap().unwrap();
    assert_eq!(after.adjective_bitmap, before_adj);
    assert_eq!(after.operational_bitmap, before_op);
    assert_eq!(after.provenance, before_prov);
}

// -----------------------------------------------------------------------
// DrawerStore::reanchor_gated — audit event written
// -----------------------------------------------------------------------

#[test]
fn reanchor_gated_audit_event_appended() {
    let estate = make_estate();
    let d = basic_capture(&estate, "audit test", "room-a", "000");
    let count_before = audit_event_count(estate.store.as_ref(), &d.id);
    assert_eq!(count_before, 1); // genesis capture event

    estate
        .store
        .reanchor_gated(&d.id, Some("room-b"), None, None, "test", None, 1_700_000_500)
        .unwrap();

    let count_after = audit_event_count(estate.store.as_ref(), &d.id);
    assert_eq!(count_after, 2); // genesis + reanchor
}

// -----------------------------------------------------------------------
// DrawerStore::reanchor_gated — not found
// -----------------------------------------------------------------------

#[test]
fn reanchor_gated_absent_row_returns_not_found() {
    let store = make_store();
    let err = store
        .reanchor_gated(
            ID_ABSENT,
            Some("new-room"),
            None,
            None,
            "test",
            None,
            1_700_000_100,
        )
        .unwrap_err();
    assert!(matches!(err, LocusKitError::DrawerNotFound { .. }));
}
