use locus_kit::drawer::Drawer;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const AI_V1: &str = "ai-v1";
pub(super) const MINILLM_V1: &str = "minillm-v1";
const TEST_PARENT: &str = "00000000-0000-4000-8000-000000000001";
pub(super) const TEST_ACTOR: &str = "test-actor";

pub(super) fn new_store() -> InMemoryDrawerStore {
    InMemoryDrawerStore::new(NOW, None).expect("store init")
}

pub(super) fn make_id() -> String {
    Uuid::new_v4().to_string()
}

pub(super) fn sample_drawer(id: &str) -> Drawer {
    let mut d = Drawer::new(
        id,
        "The quarterly planning meeting moved to Thursday. Sarah sends invites Monday.",
        TEST_PARENT,
        "bilby",
        NOW,
        "test-v1",
    );
    d.udc_code = "001".to_string();
    d
}
