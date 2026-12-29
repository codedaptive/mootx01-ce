use crate::drawer_store_inmemory::InMemoryDrawerStore;
use crate::estate_types::LatticeAnchor;
use crate::learned_reference::LearnedReference;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn open_store() -> InMemoryDrawerStore {
    // InMemoryDrawerStore::new allocates InMemoryStorage internally —
    // backend identity is visible at the type, not the argument.
    InMemoryDrawerStore::new(NOW, None).unwrap()
}

pub(super) fn sample(id: &str, source_catalog_id: &str, filed_at: i64) -> LearnedReference {
    LearnedReference::new(
        id.to_string(),
        source_catalog_id.to_string(),
        "https://example.com/spec".to_string(),
        LatticeAnchor::udc("004"),
        "learner".to_string(),
        filed_at,
    )
}
