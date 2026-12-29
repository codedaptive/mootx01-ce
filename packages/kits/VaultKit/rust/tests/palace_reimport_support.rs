//! The estate, fixture palace and pre-KH reshape helpers shared by the PalaceBridge lib tests and
//! the integration program. Reached by `#[path]` from `src/palace_bridge_tests/support.rs` and
//! `tests/integration/main.rs`; not a test target of its own.

use std::sync::Arc;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};

/// Fixed operation instant (ms) used across the tests that reach this file.
pub(crate) const NOW: i64 = 1_000_000_000_000i64;

pub(crate) fn fixture_palace_root() -> std::path::PathBuf {
    // Same fixture used by MemPalaceChromaAdapterTests.
    let manifest = env!("CARGO_MANIFEST_DIR");
    std::path::PathBuf::from(manifest)
        .join("../Tests/VaultKitTests/Fixtures/mempalace")
}

/// An in-memory estate that keeps the concrete store, so the reshape and the tests can reach
/// row-level storage.
pub(crate) fn open_estate_with_store() -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coordinator
        .open(
            Arc::clone(&store) as Arc<dyn DrawerStore>,
            OwnerCredentials::new("backfill-reimport-rust-tests"),
            0,
            100,
        )
        .expect("open estate");
    (coordinator, handle, store)
}

/// Rewrite every imported fact that has a key or a triple id into the pre-KH Rust shape: the palace
/// key (or, when the triple named no key, the triple's own id) back
/// in `sourceDrawerID` with the identity columns cleared. Facts with
/// neither are left as imported. Returns the (keyed, triple-id)
/// fact-id lists.
pub(crate) fn reshape_to_pre_kh(
    coordinator: &EstateCoordinator,
    handle: &EstateHandle,
    store: &InMemoryDrawerStore,
) -> (Vec<String>, Vec<String>) {
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::types::{Column, TypedValue};
    let storage = DrawerStore::storage(store).expect("in-memory store exposes storage");
    let rows = storage.row_store();
    let mut keyed = Vec::new();
    let mut triple_ids = Vec::new();
    for f in coordinator.recall_kg_facts(handle).unwrap() {
        // Pre-KH Rust effective_src: the source key when the triple
        // named one, else the triple's own id.
        let legacy = if !f.foreign_source_key.is_empty() {
            keyed.push(f.id.clone());
            f.foreign_source_key.clone()
        } else if !f.foreign_record_id.is_empty() {
            triple_ids.push(f.id.clone());
            f.foreign_record_id.clone()
        } else {
            continue;
        };
        let mut values = std::collections::BTreeMap::new();
        values.insert("sourceDrawerID".to_string(), TypedValue::Text(legacy));
        values.insert("foreignSourceKey".to_string(), TypedValue::Text(String::new()));
        values.insert("foreignRecordID".to_string(), TypedValue::Text(String::new()));
        rows.update(
            "kg_facts",
            values,
            &StoragePredicate::Eq(
                Column::new("kg_facts", "id"),
                TypedValue::Text(f.id.clone()),
            ),
        )
        .unwrap();
    }
    (keyed, triple_ids)
}
