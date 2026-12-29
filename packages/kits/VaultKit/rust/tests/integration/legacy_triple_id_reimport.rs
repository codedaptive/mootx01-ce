//! After an import, one fact row is changed so it no longer matches its palace triple (cases 1-3
//! on an estate reshaped to the pre-KH shape, case 4 on one not reshaped). After the re-import the
//! 5 imported facts become 7 (cases 1, 2 and 4) or 8 (case 3), and 1 triple is skipped.
//! Integration: it drives a real in-memory estate through `PalaceBridge::import_palace` and reads
//! the fixture palace from disk.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use genius_locus_kit::EncodeSpeed;
use locus_kit::drawer_store::DrawerStore;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

use crate::palace_reimport_support::{fixture_palace_root, open_estate_with_store, reshape_to_pre_kh, NOW};
use vault_kit::palace_bridge::PalaceBridge;

#[test]
fn reimport_against_unmigrated_pre_kh_shape_legacy_cases() {
    let cases = [
        ("different object", true, "skippy", "knows", "object", "different-object", 7),
        ("different local drawer", true, "skippy", "knows", "sourceDrawerID", "local-drawer-not-the-id", 7),
        ("keyed triple id is not a fallback", true, "fleet", "works_with", "sourceDrawerID", "t_fleet_works_with_skippy_0001", 8),
        ("keyed row is not legacy", false, "skippy", "knows", "foreignSourceKey", "t_minimal_0002", 7),
    ];
    for (name, reshape, subject, predicate, column, value, expected_count) in cases {
        let palace_root = fixture_palace_root();
        let (coordinator, handle, store) = open_estate_with_store();
        let coordinator = Arc::new(Mutex::new(coordinator));
        PalaceBridge::new(Arc::clone(&coordinator))
            .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
            .unwrap();
        if reshape {
            reshape_to_pre_kh(&coordinator.lock().unwrap(), &handle, &store);
        }
        let facts = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap();
        assert_eq!(facts.len(), 5, "{name}: fixture fact count");
        let main = facts.iter().find(|f| f.subject == subject && f.predicate == predicate)
            .unwrap_or_else(|| panic!("{name}: main fact not found"));
        let storage = DrawerStore::storage(store.as_ref()).unwrap();
        let mut values = BTreeMap::new();
        values.insert(column.to_string(), TypedValue::Text(value.to_string()));
        storage.row_store().update(
            "kg_facts",
            values,
            &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(main.id.clone())),
        ).unwrap();
        let second = PalaceBridge::new(Arc::clone(&coordinator))
            .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
            .unwrap();
        assert_eq!(coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), expected_count, "{name}: fact count after reimport");
        assert_eq!(second.items_skipped, 1, "{name}: skipped triples");
    }
}
