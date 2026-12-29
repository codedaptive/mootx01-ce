use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use uuid::Uuid;

pub(super) use super::drawer_support::{make_id, new_store, sample_drawer, AI_V1, MINILLM_V1, NOW, TEST_ACTOR};

pub(super) const SAMPLE_SUBJECT: &str =
    "Quarterly planning moved to Thursday; Sarah sends invites Monday; travel plans need updating.";

/// Fetch a drawer or panic with its id.
pub(super) fn get(store: &InMemoryDrawerStore, id: &str) -> Drawer {
    store
        .get_drawer(id)
        .expect("get_drawer")
        .unwrap_or_else(|| panic!("drawer {id} must exist"))
}

pub(super) fn set_lineage(storage: &InMemoryStorage, id: &str, lineage: &str) {
    let predicate = StoragePredicate::Eq(
        Column::new("drawers", "id"),
        TypedValue::Text(id.to_string()),
    );
    assert_eq!(storage.row_store().update(
        "drawers",
        BTreeMap::from([("lineageID".to_string(), TypedValue::Text(lineage.to_string()))]),
        &predicate,
    ).unwrap(), 1);
}

pub(super) fn corrupt_debt_fixture() -> (Arc<InMemoryStorage>, InMemoryDrawerStore, Vec<String>, Vec<String>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap();
    let mut corrupt_ids = Vec::new();
    for offset in 0..40 {
        let id = make_id();
        let mut drawer = sample_drawer(&id);
        drawer.event_time = NOW - 100 + offset;
        store.add_drawer(&drawer, NOW).unwrap();
        set_lineage(&storage, &id, "not-a-uuid");
        corrupt_ids.push(id);
    }
    let mut good_ids = Vec::new();
    for offset in 0..3 {
        let id = make_id();
        let mut drawer = sample_drawer(&id);
        drawer.event_time = NOW + 100 + offset;
        store.add_drawer(&drawer, NOW).unwrap();
        good_ids.push(id);
    }
    (storage, store, corrupt_ids, good_ids)
}
