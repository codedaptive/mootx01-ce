// codechi:test zit
//! Room, wing and container reads order tied rows by eventTime, then content
//! bytes, then id compared case-insensitively (LOCUSKIT_SPEC 3.21.0).
//!
//! The ids mix cases, as a store holding rows from both ports has them, so
//! stored-byte order (0a, C0, a0) differs from case-insensitive order (0a, a0,
//! C0). Event time leads: ff is filed in the middle of the run but reads first,
//! because its event time is one second earlier. The NFD "cafe\u{301}" reads
//! before the NFC "caf\u{e9}" (byte 0x65 before 0xC3) although its id is the
//! larger; both sort before the four "tied room read row" drawers. Read order:
//! ff, 0c (NFD), 0b (NFC), 0a, a0, C0.

use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::node_store::NodeStore;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// Filing order, ids as stored. Rows 0-2 tie on event time and content; row 3
/// has an event time one second earlier; rows 4 and 5 are NFC and NFD of one word.
const FILED: [&str; 6] = [
    "C0000000-0000-4000-8000-000000000001",
    "0a000000-0000-4000-8000-000000000002",
    "a0000000-0000-4000-8000-000000000003",
    "ff000000-0000-4000-8000-000000000004",
    "0b000000-0000-4000-8000-000000000005",
    "0c000000-0000-4000-8000-000000000006",
];
const CONTENT: [&str; 6] = [
    "tied room read row", "tied room read row", "tied room read row", "tied room read row",
    "caf\u{e9}", "cafe\u{301}",
];
/// The read order every room read must return, in stored spelling.
const READ_ORDER: [&str; 6] = [FILED[3], FILED[5], FILED[4], FILED[1], FILED[2], FILED[0]];

/// Deletes the SQLite file and its WAL/SHM companions on drop.
struct TempDb(String);

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{}", self.0, suffix));
        }
    }
}

#[test]
fn tied_rows_read_by_content_bytes_then_case_insensitive_id_from_every_room_read() {
    let db = TempDb(format!("{}/room_tie_{}.db", env!("CARGO_TARGET_TMPDIR"), Uuid::new_v4().simple()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("store"));
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).expect("estate");
    let nodes = NodeStore::new(store.storage().expect("storage"), None);
    let root = nodes.root_node().expect("root").expect("a root");
    let wing = nodes.create_node("Tie Wing", root.id, NOW + 1).expect("wing");
    let room = nodes.create_node("Tie Room", wing.id, NOW + 2).expect("room");
    for (i, id) in FILED.iter().enumerate() {
        let mut d = Drawer::new(*id, CONTENT[i], room.id.to_string(), "bilby", NOW + i as i64, "minilm-v6");
        d.udc_code = "001".to_string();
        d.event_time = if i == 3 { NOW - 1_000 } else { NOW };
        store.add_drawer(&d, NOW).expect("add drawer");
    }

    // Ids are read back as stored, not normalised, so the assertions see both cases.
    let ids = |rows: Vec<Drawer>| rows.into_iter().map(|d| d.id).collect::<Vec<String>>();
    assert_eq!(ids(store.drawers_in_wing_room("Tie Wing", "Tie Room").expect("room read")), READ_ORDER, "room read");
    assert_eq!(ids(store.drawers_in_wing("Tie Wing").expect("wing read")), READ_ORDER, "wing read");
    assert_eq!(ids(estate.drawers_in_container(&room.id.to_string()).expect("container read")), READ_ORDER, "container read");
}
