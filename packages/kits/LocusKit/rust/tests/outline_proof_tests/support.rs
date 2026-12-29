//! Helpers shared by the outline proof tests: test UUIDs, drawers, parent tunnels and the two stores.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use crate::scratch::ScratchDir;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const LATER: i64 = 1_700_000_100;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Deterministic test UUID from a short label.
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
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes).to_string()
}

pub(super) fn sample_drawer(id: &str) -> Drawer {
    let resolved = tid(id);
    let parent_id = tid("node-w-r");
    let mut d = Drawer::new(&resolved, &format!("content-{}", id), &parent_id, "bilby", NOW, "minilm-v6");
    d.udc_code = "001".to_string();
    d
}

pub(super) fn parent_tunnel(child: &str, parent: &str, order_key: f64, now: i64) -> Tunnel {
    let mut t = Tunnel::new(
        Uuid::new_v4().to_string(),
        "w".to_string(), "r".to_string(),
        "w".to_string(), "r".to_string(),
        "parent".to_string(),
        "bilby".to_string(),
        now,
    );
    t.kind = TunnelKind::Parent;
    t.source_drawer_id = Some(tid(child));
    t.target_drawer_id = Some(tid(parent));
    t.order_key = Some(order_key);
    t
}

/// A SQLite path inside a per-test scratch directory. The directory, and the
/// `-wal` / `-shm` siblings inside it, are removed when the guard drops. Bind
/// the guard before any store opened on `path`: locals drop in reverse order,
/// so the store closes before the directory goes.
pub(super) struct TempDb {
    pub(super) path: String,
    _scratch: ScratchDir,
}
impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("outline-proof");
        let path = scratch.file("outline_test.db");
        TempDb { path, _scratch: scratch }
    }
}

pub(super) fn open_inmemory() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(NOW, None).unwrap()
}

pub(super) fn open_sqlite(path: &str) -> SqliteDrawerStore {
    SqliteDrawerStore::from_path(path, NOW, None, 5.0).unwrap()
}
