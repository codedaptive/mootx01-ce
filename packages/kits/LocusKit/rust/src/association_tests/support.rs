use crate::association::Association;
use crate::drawer_store_inmemory::InMemoryDrawerStore;
use crate::estate_types::LatticeAnchor;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn open_store() -> InMemoryDrawerStore {
    // InMemoryDrawerStore::new allocates InMemoryStorage internally —
    // backend identity is visible at the type, not the argument.
    InMemoryDrawerStore::new(NOW, None).unwrap()
}

pub(super) fn sample(id: &str, source_room: &str, target_room: &str, filed_at: i64) -> Association {
    Association::new(
        id.to_string(),
        "wing-a".to_string(),
        source_room.to_string(),
        "wing-b".to_string(),
        target_room.to_string(),
        "co-recalled".to_string(),
        LatticeAnchor::udc("547"),
        "dreaming".to_string(),
        filed_at,
    )
}
