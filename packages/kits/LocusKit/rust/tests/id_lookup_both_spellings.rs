// codechi:test zit
//! Node-reference lookups match both stored spellings (LOCUSKIT_SPEC § ID binding):
//! a tree Swift wrote in uppercase TEXT is found by NodeStore, scoped drawer reads,
//! name resolution and lineage reads, on SQLite. Live PostgreSQL: postgres_live_tests.rs.

use crate::support::swift_spelled_tree;

use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use uuid::Uuid;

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
fn a_swift_spelled_node_tree_is_found_by_rust_lookups_on_sqlite() {
    let db = TempDb(format!("{}/id_lookup_{}.db", env!("CARGO_TARGET_TMPDIR"), Uuid::new_v4().simple()));
    let store = SqliteDrawerStore::from_path(&db.0, 1_700_000_000_000, None, 5.0).expect("store");
    swift_spelled_tree::verify(Arc::new(store) as Arc<dyn DrawerStore>);
}
