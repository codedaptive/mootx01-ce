// codechi:test zit
use super::support::*;

// --- capture container-fingerprint maintenance ---

/// The instant (epoch ms) of the span-index write: later than the fixture's
/// 1.7e12 store and capture instants.
const SPAN_NOW: i64 = 1_800_000_000_000;

#[test]
fn frozen_open_uses_current_private_fingerprints_without_persisting() {
    let live = make_estate();
    let drawer = basic_capture(&live, "frozen span candidate", "study");
    let before = live.store.room_level_fingerprints().unwrap();
    let names = live.store.resolve_node_names(&[drawer.parent_node_id.clone()]).unwrap();
    let (wing, _) = names.get(&drawer.parent_node_id).unwrap();
    let wing_before = live.store.get_container_fingerprint(wing, "").unwrap();
    live.store.set_span_indexed_at(&drawer.id, SPAN_NOW).unwrap();
    assert_eq!(live.store.room_level_fingerprints().unwrap(), before);
    let manifest_before = live.store.read_manifest().unwrap();
    let frozen = Estate::open_with_policy(
        Arc::clone(&live.store), OwnerCredentials::new("frozen-reader"),
        crate::estate::IdentityPosture::Federating { identity_folder: None }, true,
    ).unwrap();
    assert_eq!(frozen.store.room_level_fingerprints().unwrap(), before);
    assert_eq!(frozen.store.get_container_fingerprint(wing, "").unwrap(), wing_before);
    assert_eq!(frozen.store.read_manifest().unwrap().ed25519_public_key, manifest_before.ed25519_public_key);
    assert_ne!(frozen.room_level_fingerprints().unwrap()[0].fingerprint.operational & DrawerFeatureFlags::SPAN_INDEXED, 0);
    let frame = RecallFrame::new(vec![Filter::HasFeatureFlag(DrawerFeatureFlags::SPAN_INDEXED)]);
    let hits = frozen.recall(frame, 1_700_000_000).collect_all();
    assert!(hits.iter().any(|hit| hit.id == drawer.id));
    assert_eq!(frozen.store.room_level_fingerprints().unwrap(), before);
}

#[test]
fn capture_ors_into_room_level_container_fingerprint() {
    // After a capture the room-level container aggregate is non-empty:
    // the capture-time OR-in maintains it.
    let estate = make_estate();
    let d = basic_capture(&estate, "alpha", "study");

    let entries = estate.store.room_level_fingerprints().unwrap();
    assert_eq!(entries.len(), 1, "the captured drawer's room is enumerated");
    let entry = &entries[0];
    // wing is resolved from the node tree, not stored on Drawer.
    let names = estate.store.resolve_node_names(&[d.parent_node_id.clone()]).unwrap();
    let (d_wing, _) = names.get(&d.parent_node_id).expect("room node must resolve");
    assert_eq!(&entry.wing, d_wing);
    assert_eq!(entry.room, "study");
    // The room aggregate equals the OR of the (single) captured drawer's
    // own bitmaps — the canonical container-fingerprint definition.
    assert_eq!(entry.fingerprint.adjective, d.adjective_bitmap);
    assert_eq!(entry.fingerprint.operational, d.operational_bitmap);
    assert_eq!(entry.fingerprint.provenance, d.provenance);
}

#[test]
fn capture_n_drawers_room_aggregate_is_or_fold_of_all() {
    // Capture N drawers into one room; the room aggregate is the bitwise
    // OR of every drawer's three bitmap fields. The OR runs through the
    // conformance-gated or_reduce kernel, so both ports produce the same room
    // aggregate for the same drawer contents.
    let estate = make_estate();
    let mut expected_adj = 0i64;
    let mut expected_op = 0i64;
    let mut expected_prov = 0i64;
    for i in 0..5 {
        let d = basic_capture(&estate, &format!("c{i}"), "den");
        expected_adj |= d.adjective_bitmap;
        expected_op |= d.operational_bitmap;
        expected_prov |= d.provenance;
    }
    let entry = estate
        .store
        .room_level_fingerprints()
        .unwrap()
        .into_iter()
        .find(|e| e.room == "den")
        .expect("den room aggregate present");
    assert_eq!(entry.fingerprint.adjective, expected_adj);
    assert_eq!(entry.fingerprint.operational, expected_op);
    assert_eq!(entry.fingerprint.provenance, expected_prov);
}

/// ADR-026: a chest is a depth-3 node under a room. A room read is the
/// subtree (drawers on the room itself plus every chest), and a drawer
/// parented to a chest still resolves to (wing, room).
#[test]
fn room_read_covers_chests_and_a_chest_resolves_to_its_room() {
    let estate = make_estate();
    let on_room = basic_capture(&estate, "on the room", "study");
    let names = estate.store.resolve_node_names(&[on_room.parent_node_id.clone()]).unwrap();
    let (wing, room) = names.get(&on_room.parent_node_id).cloned().expect("room names");
    assert_eq!(room, "study");
    let node_store = estate.node_store().expect("node store").clone();
    let room_node = Uuid::parse_str(&on_room.parent_node_id).expect("room node id");
    let chest = node_store.create_node("chest-1", room_node, 1_700_000_002_000).unwrap();
    assert_eq!(chest.depth, 3);
    let in_chest = Drawer::new(
        Uuid::new_v4().to_string(), "in the chest", chest.id.to_string(), "alice",
        1_700_000_003_000, "test-v1",
    );
    estate.store.add_drawer(&in_chest, 1_700_000_003_000).unwrap();
    basic_capture(&estate, "elsewhere", "kitchen");

    let read: Vec<String> = estate
        .store
        .drawers_in_wing_room(&wing, "study")
        .unwrap()
        .into_iter()
        .map(|d| d.id)
        .collect();
    assert_eq!(read, vec![on_room.id.clone(), in_chest.id.clone()], "the room read is the subtree, in event_time order");

    let resolved = estate.store.resolve_node_names(&[chest.id.to_string()]).unwrap();
    assert_eq!(resolved.get(&chest.id.to_string()).cloned(), Some((wing.clone(), "study".to_string())));
}

#[test]
fn capture_distinct_rooms_yield_distinct_room_aggregates() {
    // Two rooms each get their own room-level aggregate; the wing-rollup
    // row (room == "") is excluded by room_level_fingerprints, so exactly
    // two entries appear.
    let estate = make_estate();
    basic_capture(&estate, "a", "study");
    basic_capture(&estate, "b", "kitchen");
    let entries = estate.store.room_level_fingerprints().unwrap();
    assert_eq!(entries.len(), 2);
    let mut rooms: Vec<String> = entries.iter().map(|e| e.room.clone()).collect();
    rooms.sort();
    assert_eq!(rooms, vec!["kitchen".to_string(), "study".to_string()]);
}

#[test]
fn populated_aggregate_drives_container_pruning_decision() {
    // Component-level prune decision over the populated aggregate. Capture
    // a hasVoice drawer into room r1 and a hasImage drawer into room r2;
    // the capture-time OR-in records each room's feature bits. A chain
    // requiring hasVoice prunes r2 (its OR lacks the bit) and keeps r1.
    // Tests BitmapEvaluator::container_survives directly; the end-to-end
    // recall path wiring is covered by recall_prunes_non_matching_container
    // and result_identity_pruned_vs_unpruned in recall_pruning.rs.
    let estate = make_estate();

    let mut voice = CaptureFrame::new(
        "v", CaptureChannel::Typed, "r1",
        LatticeAnchor::udc("5"), "alice", "test-v1",
    );
    voice.feature_flags = DrawerFeatureFlags::HAS_VOICE;
    estate.capture(voice, 1_700_000_001).unwrap();

    let mut image = CaptureFrame::new(
        "i", CaptureChannel::Typed, "r2",
        LatticeAnchor::udc("5"), "alice", "test-v1",
    );
    image.feature_flags = DrawerFeatureFlags::HAS_IMAGE;
    estate.capture(image, 1_700_000_001).unwrap();

    let entries = estate.store.room_level_fingerprints().unwrap();
    let r1 = entries.iter().find(|e| e.room == "r1").expect("r1 aggregate");
    let r2 = entries.iter().find(|e| e.room == "r2").expect("r2 aggregate");

    let chain = [Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_VOICE)];
    // r1 carries the hasVoice bit → survives the prune; r2 does not → pruned.
    assert!(BitmapEvaluator::container_survives(&chain, r1.fingerprint));
    assert!(!BitmapEvaluator::container_survives(&chain, r2.fingerprint));
}

#[test]
fn reopen_backfills_container_aggregate_from_active_drawers() {
    // Soundness contract (spec § 11.5): the aggregate must cover every
    // active row. Capture builds the aggregate incrementally; reopening the
    // estate over the same storage rebuilds it from the active drawer set.
    // Either way the room aggregate covers the captured drawer's bits.
    let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    let d = basic_capture(&estate, "alpha", "study");

    // Reopen over the SAME backing store; from_manifest backfills.
    let reopened = Estate::open(store, OwnerCredentials::new("owner")).unwrap();
    let entry = reopened
        .store
        .room_level_fingerprints()
        .unwrap()
        .into_iter()
        .find(|e| e.room == "study")
        .expect("study aggregate present after reopen");
    assert_eq!(entry.fingerprint.adjective, d.adjective_bitmap);
    assert_eq!(entry.fingerprint.operational, d.operational_bitmap);
    assert_eq!(entry.fingerprint.provenance, d.provenance);
}
