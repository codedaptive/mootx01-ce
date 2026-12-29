// codechi:test zit
//! Wing, room and taxonomy summaries on `SqliteDrawerStore`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::summaries::WingSummary;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer_with_nodes};

// ---------------------------------------------------------------------------
// § 7 — Summary surface (parity)
// ---------------------------------------------------------------------------

#[test]
fn list_wings_and_list_rooms() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let d1 = sample_drawer_with_nodes(&store, "d1", "w1", "k", "a");
    let d2 = sample_drawer_with_nodes(&store, "d2", "w1", "study", "b");
    let d3 = sample_drawer_with_nodes(&store, "d3", "w2", "lab", "c");
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    store.add_drawer(&d3, NOW).unwrap();
    let wings: Vec<WingSummary> = store.list_wings().unwrap();
    assert_eq!(wings.len(), 2);
    assert_eq!(wings[0].name, "w1");
    assert_eq!(wings[0].drawer_count, 2);
    assert_eq!(wings[0].room_count, 2);
    let rooms = store.list_rooms(Some("w1")).unwrap();
    assert_eq!(rooms.len(), 2);
    let all_rooms = store.list_rooms(None).unwrap();
    assert_eq!(all_rooms.len(), 3);
}

#[test]
fn taxonomy_equals_list_wings() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let d = sample_drawer_with_nodes(&store, "d1", "w1", "k", "a");
    store.add_drawer(&d, NOW).unwrap();
    assert_eq!(store.taxonomy().unwrap(), store.list_wings().unwrap());
}
