// codechi:test zit
use super::*;
use super::support::{make_estate, NOW};

// -----------------------------------------------------------------------
// §11.5 coverage: single capture covers room and wing for all three bitmaps
// -----------------------------------------------------------------------

/// After adding a drawer through the sanctioned path (`Estate::capture`),
/// all three bitmap fields must be fully covered by both the room-level AND
/// the wing-level container aggregate: `aggregate & drawer_bits == drawer_bits`
/// for adjective, operational, and provenance.
#[test]
fn add_coverage_guarantee_all_three_bitmaps() {
    let (estate, store) = make_estate();

    // Build a frame with non-trivial values in all three bitmap axes.
    // The Voiced channel sets operational bits 0–5 to raw 1. Restricted
    // sensitivity sets adjective bits 6–11 to raw 32. Observed source type
    // sets provenance bits 0–5 to raw 1. content_kind stays at its default,
    // Prose (raw 0), so it adds no bits. Together these give non-zero values
    // in all three fields.
    let mut frame = CaptureFrame::new(
        "coverage-test",
        CaptureChannel::Voiced,
        "r-cov",
        LatticeAnchor::udc("004"),
        "cov-tester",
        "model-v1",
    );
    frame.sensitivity = AdjectiveSensitivity::Restricted;
    frame.source_type = SourceType::Observed;

    let drawer = estate.capture(frame, NOW).unwrap();

    // wing/room resolved from node tree via parent_node_id.
    let names = store.resolve_node_names(&[drawer.parent_node_id.clone()]).unwrap();
    let (wing, room) = names.get(&drawer.parent_node_id).expect("node must resolve");
    let wing = wing.clone();
    let room = room.clone();

    // Room-level aggregate must cover all three fields.
    let room_fp = store
        .get_container_fingerprint(&wing, &room)
        .unwrap()
        .expect("room aggregate must exist after capture");
    assert_eq!(
        room_fp.adjective & drawer.adjective_bitmap,
        drawer.adjective_bitmap,
        "room adjective aggregate must cover drawer.adjective_bitmap"
    );
    assert_eq!(
        room_fp.operational & drawer.operational_bitmap,
        drawer.operational_bitmap,
        "room operational aggregate must cover drawer.operational_bitmap"
    );
    assert_eq!(
        room_fp.provenance & drawer.provenance,
        drawer.provenance,
        "room provenance aggregate must cover drawer.provenance"
    );

    // Wing-level rollup (room == "") must also cover all three fields.
    let wing_fp = store
        .get_container_fingerprint(&wing, "")
        .unwrap()
        .expect("wing aggregate must exist after capture");
    assert_eq!(
        wing_fp.adjective & drawer.adjective_bitmap,
        drawer.adjective_bitmap,
        "wing adjective aggregate must cover drawer.adjective_bitmap"
    );
    assert_eq!(
        wing_fp.operational & drawer.operational_bitmap,
        drawer.operational_bitmap,
        "wing operational aggregate must cover drawer.operational_bitmap"
    );
    assert_eq!(
        wing_fp.provenance & drawer.provenance,
        drawer.provenance,
        "wing provenance aggregate must cover drawer.provenance"
    );
}

// -----------------------------------------------------------------------
// §11.5 coverage: two drawers in same room, aggregate covers both
// -----------------------------------------------------------------------

/// Two drawers in the same room: aggregate covers both, so no field of
/// either drawer is absent from the aggregate.
#[test]
fn add_coverage_two_drawers_same_room() {
    let (estate, store) = make_estate();

    let frame1 = CaptureFrame::new(
        "first",
        CaptureChannel::Voiced,
        "r-cov2",
        LatticeAnchor::udc("004"),
        "t",
        "m",
    );
    let frame2 = CaptureFrame::new(
        "second",
        CaptureChannel::Typed,
        "r-cov2",
        LatticeAnchor::udc("004"),
        "t",
        "m",
    );

    let d1 = estate.capture(frame1, NOW).unwrap();
    let d2 = estate.capture(frame2, NOW + 1).unwrap();

    // wing resolved from node tree via parent_node_id.
    let names = store.resolve_node_names(&[d1.parent_node_id.clone()]).unwrap();
    let (wing, _) = names.get(&d1.parent_node_id).expect("node must resolve");

    let room_fp = store
        .get_container_fingerprint(wing, "r-cov2")
        .unwrap()
        .expect("room aggregate must exist after two captures");

    // The aggregate must cover d1's bits AND d2's bits.
    assert_eq!(room_fp.adjective & d1.adjective_bitmap, d1.adjective_bitmap,
               "aggregate must cover d1 adjective");
    assert_eq!(room_fp.adjective & d2.adjective_bitmap, d2.adjective_bitmap,
               "aggregate must cover d2 adjective");
    assert_eq!(room_fp.operational & d1.operational_bitmap, d1.operational_bitmap,
               "aggregate must cover d1 operational");
    assert_eq!(room_fp.operational & d2.operational_bitmap, d2.operational_bitmap,
               "aggregate must cover d2 operational");
    assert_eq!(room_fp.provenance & d1.provenance, d1.provenance,
               "aggregate must cover d1 provenance");
    assert_eq!(room_fp.provenance & d2.provenance, d2.provenance,
               "aggregate must cover d2 provenance");
}
