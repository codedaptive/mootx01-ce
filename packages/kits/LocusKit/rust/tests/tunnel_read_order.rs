// codechi:test zit
//! Tunnel reads order by filing time, then tunnel id, in both ports
//! (LOCUSKIT_SPEC § ID binding, tunnel read order). A lens walks the tunnels in
//! this order, so ties at one filing time must break the same way in both ports.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::tunnel::Tunnel;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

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
fn tunnels_filed_at_one_time_read_in_id_order() {
    let db = TempDb(format!("{}/tunnel_order_{}.db", env!("CARGO_TARGET_TMPDIR"), Uuid::new_v4().simple()));
    let store = SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("store");
    // Filed in an order that is not id order: C, A, B; then one later.
    for (id, filed_at) in [("C", NOW), ("A", NOW), ("B", NOW), ("0-later", NOW + 1)] {
        let mut t = Tunnel::new(
            id.to_string(), "w".to_string(), "r".to_string(), "w".to_string(), "r".to_string(),
            "relates".to_string(), "test".to_string(), filed_at);
        t.source_drawer_id = Some(format!("s-{id}"));
        t.target_drawer_id = Some(format!("t-{id}"));
        store.add_tunnel(&t).expect("add tunnel");
    }
    let ids = |ts: Vec<Tunnel>| ts.into_iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!(ids(store.tunnels_from_wing("w").unwrap()), vec!["A", "B", "C", "0-later"]);
    assert_eq!(ids(store.tunnels_from_wing_room("w", "r").unwrap()), vec!["A", "B", "C", "0-later"]);
}
