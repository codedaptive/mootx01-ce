//! Drawer builders and tunnel ids shared by the sensitivity inheritance tests.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use substrate_kernel::bit_field;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;
const TEST_PARENT: &str = "00000000-0000-4000-8000-000000000001";

// ─── helpers ──────────────────────────────────────────────────────────────────

pub(super) fn new_store() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(NOW, None).expect("store init")
}

fn make_id() -> String {
    Uuid::new_v4().to_string()
}

/// Create a plain constituent drawer with the given sensitivity in bits 6–11
/// of `adjective_bitmap`. Callers must call `store.add_drawer` before using
/// the ID as a constituent in consolidation.
pub(super) fn constituent_drawer(sensitivity: AdjectiveSensitivity) -> Drawer {
    let mut d = Drawer::new(
        make_id(),
        "constituent content",
        TEST_PARENT,
        "newton",
        NOW,
        "test-model-v1",
    );
    d.udc_code = "001".to_string();
    // Stamp sensitivity into bits 6–11 of adjective_bitmap (cookbook §2.3).
    d.adjective_bitmap = bit_field::write_field(sensitivity.raw_value(), 0i64, 6, 6);
    d
}

/// Create a vague drawer (IS_VAGUE bit set) with the given sensitivity.
pub(super) fn vague_drawer(sensitivity: AdjectiveSensitivity) -> Drawer {
    let mut d = Drawer::new(
        make_id(),
        "vague cluster",
        TEST_PARENT,
        "newton",
        NOW,
        "test-model-v1",
    );
    d.udc_code = "001".to_string();
    d.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    // Stamp sensitivity into bits 6–11 of adjective_bitmap (cookbook §2.3).
    d.adjective_bitmap = bit_field::write_field(sensitivity.raw_value(), 0i64, 6, 6);
    d
}

/// Return the `_consolidated_from` tunnel ID between a vague drawer and a
/// constituent: `_consolidated_from:{vague_id}:{constituent_id}`.
pub(super) fn cf_tunnel_id(vague_id: &str, constituent_id: &str) -> String {
    format!("_consolidated_from:{}:{}", vague_id, constituent_id)
}
