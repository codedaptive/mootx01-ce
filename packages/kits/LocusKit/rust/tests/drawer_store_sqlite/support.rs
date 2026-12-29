//! Shared setup for the `drawer_store_sqlite` tests.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::node_store::NodeStore;
use uuid::Uuid;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_700_000_000;

// ---------------------------------------------------------------------------
// Test infrastructure
// ---------------------------------------------------------------------------

/// A SQLite file in a per-test scratch directory. The directory is removed on
/// drop, taking the file and its WAL/SHM siblings with it, on pass and on
/// panic. `_scratch` is the last field, so it drops after `path`.
pub(super) struct TempDb {
    pub(super) path: String,
    pub(super) _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("sqlite");
        let path = scratch.file("store.db");
        TempDb {
            path,
            _scratch: scratch,
        }
    }

    pub(super) fn path(&self) -> &str {
        &self.path
    }
}

/// Open a fresh `SqliteDrawerStore` at the given path.
pub(super) fn open_sqlite(path: &str) -> SqliteDrawerStore {
    SqliteDrawerStore::from_path(path, NOW, None, 5.0).unwrap()
}

/// Deterministic UUID from a short label. Mirrors `tid()` in the
/// `InMemoryDrawerStore` unit tests (`src/drawer_store_inmemory/tests/support.rs`) so IDs are consistent between the
/// two test suites (e.g., `tid("d1")` yields the same UUID string here
/// as in `drawer_store_inmemory::tests`).
pub(super) fn tid(label: &str) -> String {
    let mut bytes = [0u8; 16];
    let mut h: u64 = 0xcbf29ce484222325;
    for (i, b) in label.bytes().enumerate() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i % 16] ^= (h & 0xff) as u8;
        bytes[(i + 7) % 16] ^= ((h >> 32) & 0xff) as u8;
    }
    #[allow(clippy::needless_range_loop)]
    for i in 0..16 {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x100000001b3);
        bytes[i] = bytes[i].wrapping_add((h & 0xff) as u8);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // variant
    Uuid::from_bytes(bytes).to_string()
}

/// Build a Drawer with all required fields populated.
/// For tests that don't need node-tree resolution (e.g. bitmap-only tests),
/// uses a deterministic parent_node_id derived from wing+room.
pub(super) fn sample_drawer(id: &str, wing: &str, room: &str, content: &str) -> Drawer {
    let resolved = match Uuid::parse_str(id) {
        Ok(_) => id.to_string(),
        Err(_) => tid(id),
    };
    let parent_id = tid(&format!("node-{}-{}", wing, room));
    let mut d = Drawer::new(&resolved, content, &parent_id, "alice", NOW, "test-v1");
    d.udc_code = "001".to_string();
    d
}

/// Seed a node tree for tests: root → wing (depth=1) → room (depth=2).
/// Returns the room node ID string.
pub(super) fn seed_node_tree(store: &SqliteDrawerStore, wing: &str, room: &str) -> String {
    let storage = store.storage().expect("storage must be available");
    let ns = NodeStore::new(storage, None);
    let root = ns.create_root("Estate", NOW).unwrap();
    let wing_node = ns.create_node(wing, root.id, NOW).unwrap();
    let room_node = ns.create_node(room, wing_node.id, NOW).unwrap();
    room_node.id.to_string()
}

/// Seed nodes and create a drawer whose parent_node_id points to the
/// real room node in the tree. Use for tests that exercise node-tree
/// resolution (drawersInWing, list_wings, recall, etc.).
pub(super) fn sample_drawer_with_nodes(
    store: &SqliteDrawerStore,
    id: &str,
    wing: &str,
    room: &str,
    content: &str,
) -> Drawer {
    let room_node_id = seed_node_tree(store, wing, room);
    let resolved = match Uuid::parse_str(id) {
        Ok(_) => id.to_string(),
        Err(_) => tid(id),
    };
    let mut d = Drawer::new(&resolved, content, &room_node_id, "alice", NOW, "test-v1");
    d.udc_code = "001".to_string();
    d
}
