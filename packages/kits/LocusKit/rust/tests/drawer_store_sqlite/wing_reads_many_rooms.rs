// codechi:test zit
//! Wing reads over more rooms than one statement binds.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::node_store::NodeStore;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// § 9 — Wing reads over more containers than one statement binds
//
// A wing's subtree is its rooms plus the chests under them, and a read
// names every one of them. These tests give a wing 901 rooms (more than
// IN_LIST_CHUNK_SIZE = 900) so the reads cross a chunk boundary; the
// results must equal what one statement would give, in the room read's
// order (eventTime, content, id).
// ---------------------------------------------------------------------------

const MANY_ROOMS: usize = 901;

/// A wing with `MANY_ROOMS` rooms, one drawer each. Drawer `i` has event
/// time `NOW + (MANY_ROOMS - i)`, so the order the read must produce is the
/// reverse of the filing order.
fn seed_wing_with_many_rooms(store: &SqliteDrawerStore) {
    let storage = store.storage().expect("storage must be available");
    let ns = NodeStore::new(storage, None);
    let root = ns.create_root("Estate", NOW).unwrap();
    let wing = ns.create_node("big", root.id, NOW).unwrap();
    let mut drawers = Vec::with_capacity(MANY_ROOMS);
    for i in 0..MANY_ROOMS {
        let room = ns.create_node(&format!("room-{i:04}"), wing.id, NOW).unwrap();
        let mut d = Drawer::new(
            &tid(&format!("many-{i}")),
            &format!("content-{i}"),
            &room.id.to_string(),
            "alice",
            NOW,
            "test-v1",
        );
        d.udc_code = "001".to_string();
        d.event_time = NOW + (MANY_ROOMS - i) as i64;
        drawers.push(d);
    }
    // The assertions exercise reads, so capture all fixture drawers in one
    // source transaction rather than committing once per room.
    store.insert_capture_batch(&drawers, NOW).unwrap();
}

#[test]
fn drawers_in_wing_spans_more_rooms_than_one_statement_binds() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    seed_wing_with_many_rooms(&store);
    let drawers = store.drawers_in_wing("big").unwrap();
    assert_eq!(drawers.len(), MANY_ROOMS);
    let expected: Vec<String> = (0..MANY_ROOMS).rev().map(|i| tid(&format!("many-{i}"))).collect();
    let got: Vec<String> = drawers.iter().map(|d| d.id.clone()).collect();
    assert_eq!(got, expected, "rows from every chunk are merged in event-time order");
}

#[test]
fn list_wings_and_rooms_count_every_room_past_one_statement() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    seed_wing_with_many_rooms(&store);
    let wings = store.list_wings().unwrap();
    assert_eq!(wings.len(), 1);
    assert_eq!(wings[0].room_count, MANY_ROOMS as i64);
    assert_eq!(wings[0].drawer_count, MANY_ROOMS as i64);
}
