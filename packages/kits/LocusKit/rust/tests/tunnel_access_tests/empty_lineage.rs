// codechi:test rit
//! A drawer whose stored lineage is empty decodes to its own row key, with the same fingerprint on every read.

use locus_kit::drawer_fingerprint::{uuid_text, EstateFingerprintFamilies};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

#[test]
fn an_empty_lineage_decodes_to_the_drawers_row_key_on_every_read() {
    let storage = std::sync::Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap();
    let id = drawer(&store, 0);
    Storage::row_store(storage.as_ref()).update("drawers",
        std::collections::BTreeMap::from([("lineageID".to_string(), TypedValue::Text(String::new()))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone()))).unwrap();
    let first = store.get_drawer(&id).unwrap().unwrap();
    let second = store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(first.lineage_id, second.lineage_id, "the same lineage on both reads");
    assert_eq!(first.lineage_id, persistence_kit::row_key_derivation::deterministic_row_key(&id),
        "the drawer's own row key");
    // Hex letters in the estate UUID, hashed in the stores' form (`uuid_text`).
    let families = EstateFingerprintFamilies::new(uuid_text(&Uuid::parse_str("C0FFEE00-4D2E-4F1A-9B3C-ABCDEF012345").unwrap()));
    assert_eq!(families.fingerprint(&first), families.fingerprint(&second), "the same fingerprint on both reads");
}
