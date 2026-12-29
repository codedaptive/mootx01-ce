//! The three-row temporal fixture shared by the temporal read tests.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_fingerprint::uuid_text;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;

// Epoch anchor in milliseconds: 1_700_100_000 seconds, the same instant.
pub(super) const EPOCH_NOW: i64 = 1_700_100_000_000;
pub(super) const CONTENT_A: &str = "temporal-fixture-alpha";
const CONTENT_B: &str = "temporal-fixture-beta";
const CONTENT_C: &str = "temporal-fixture-gamma";

// ---------------------------------------------------------------------------
// Test infrastructure
// ---------------------------------------------------------------------------

/// Deterministic UUID from a short label.
fn tid(label: &str) -> String {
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
    uuid::Uuid::from_bytes(bytes).to_string()
}

pub(super) fn make_store() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(EPOCH_NOW, None).unwrap()
}

/// The estate UUID that the store assigned on first open, as the hash text the
/// store's fingerprints use (`uuid_text`, Swift's uppercase `uuidString`): the
/// manifest holds the writer's spelling, which is not the hash input.
pub(super) fn estate_uuid(store: &InMemoryDrawerStore) -> String {
    uuid_text(&uuid::Uuid::parse_str(&store.read_manifest().unwrap().estate_uuid).unwrap())
}

/// Build a Drawer with a specific event_time.
pub(super) fn temporal_drawer(id: &str, content: &str, event_time: i64) -> Drawer {
    let mut d = Drawer::new(
        tid(id),
        content,
        "test-parent",
        "bilby",
        EPOCH_NOW,
        "minilm-v6",
    );
    d.event_time = event_time;
    d
}

/// Insert the three-row fixture. Returns (d1, d2, d3).
pub(super) fn build_fixture(store: &InMemoryDrawerStore) -> (Drawer, Drawer, Drawer) {
    let d1 = temporal_drawer("tr-d1", CONTENT_A, EPOCH_NOW);
    let d2 = temporal_drawer("tr-d2", CONTENT_B, EPOCH_NOW + 100_000);
    let d3 = temporal_drawer("tr-d3", CONTENT_C, EPOCH_NOW + 200_000);
    store.add_drawer(&d1, EPOCH_NOW).unwrap();
    store.add_drawer(&d2, EPOCH_NOW).unwrap();
    store.add_drawer(&d3, EPOCH_NOW).unwrap();
    (d1, d2, d3)
}
