//! Helpers shared by the tunnel access tests: tunnels, drawers at a tier or an off-tier raw value, the store over its storage, and the refusal check.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::tunnel::Tunnel;
use persistence_kit::*;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_790_000_000;

pub(super) fn tunnel(id: &str, adjective: i64) -> Tunnel {
    let mut t = Tunnel::new(id.to_string(), "w".into(), "r".into(), "w".into(), "r2".into(),
        "references".into(), "test-agent".into(), NOW);
    t.adjective_bitmap = adjective;
    t
}

/// A drawer filed at sensitivity tier `tier`.
pub(super) fn drawer(store: &InMemoryDrawerStore, tier: i64) -> String {
    let id = Uuid::new_v4().to_string();
    let mut d = Drawer::new(&id, &format!("drawer at tier {tier}"), &Uuid::new_v4().to_string(), "test-agent", NOW, "test-v1");
    d.udc_code = "004".to_string();
    d.adjective_bitmap = tier << 6;
    store.add_drawer(&d, NOW).unwrap();
    id
}

pub(super) fn assert_refused(result: Result<(), LocusKitError>, adjective: i64, field: &str) {
    match result {
        Err(LocusKitError::InvalidContent(detail)) => {
            assert!(detail.contains("adjectiveBitmap") && detail.contains(field), "{adjective}: names the field: {detail}");
            assert!(!detail.contains(&adjective.to_string()) && !detail.contains(&((adjective >> 6) & 63).to_string()),
                "{adjective}: names no value: {detail}");
        }
        other => panic!("{adjective}: {other:?}"),
    }
}

/// A drawer filed at a declared tier, then given the raw bits 6-11 value
/// `raw` directly in storage (an off-tier row, as a corrupt or foreign write
/// would leave it).
pub(super) fn drawer_at_raw(storage: &persistence_kit::inmemory::InMemoryStorage, store: &InMemoryDrawerStore, raw: i64) -> String {
    let id = drawer(store, 0);
    Storage::row_store(storage).update("drawers",
        std::collections::BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(raw << 6))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone()))).unwrap();
    id
}

pub(super) fn store_with_storage() -> (std::sync::Arc<persistence_kit::inmemory::InMemoryStorage>, InMemoryDrawerStore) {
    let storage = std::sync::Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap();
    (storage, store)
}
