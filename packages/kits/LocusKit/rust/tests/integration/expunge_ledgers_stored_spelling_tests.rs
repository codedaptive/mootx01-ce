use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::{Column, Storage, StorageError, StoragePredicate, TypedValue};
use uuid::Uuid;

use crate::scratch::ScratchDir;

/// An expunge by a mixed-case caller id records the drawer in `erasure_ledger` under the stored row's
/// id, so the inbound seam refuses a peer's copy in its upper and lower spellings.
#[test]
fn parity_expunge_ledgers_stored_spelling_and_refuses_inbound_copies() {
    const NOW: i64 = 1_790_000_000;
    const LOWER: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    const MIXED: &str = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    const UPPER: &str = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D";

    let mut failures = Vec::new();
    for (backend, sqlite) in [("InMemory", false), ("SQLite", true)] {
        let result = std::panic::catch_unwind(|| {
            let scratch = ScratchDir::new("expunge-stored-spelling");
            let store: Box<dyn DrawerStore> = if sqlite {
                Box::new(SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), NOW, None, 5.0).unwrap())
            } else {
                Box::new(InMemoryDrawerStore::new(NOW, None).unwrap())
            };
            let raw = store.storage().unwrap();
            let mut drawer = Drawer::new(LOWER, "a private note", &Uuid::new_v4().to_string(), "test", NOW, "test-v1");
            drawer.udc_code = "001".into();
            store.add_drawer(&drawer, NOW).unwrap();
            let sibling_id = "22222222-2222-4222-8222-222222222222";
            let mut sibling = Drawer::new(sibling_id, "a sibling note", &drawer.parent_node_id, "test", NOW, "test-v1");
            sibling.lineage_id = drawer.lineage_id;
            store.add_drawer(&sibling, NOW).unwrap();

            let spellings = || [LOWER, MIXED, UPPER].into_iter().map(|id| TypedValue::Text(id.into())).collect();
            let drawer_ids = StoragePredicate::In(Column::new("drawers", "id"), spellings());
            let mut rows = raw.row_store().query("drawers", Some(&drawer_ids), &[], None, None).unwrap();
            assert_eq!(rows.len(), 1, "{backend}: one stored drawer");
            let mut peer_copy = rows.remove(0).values;
            assert_eq!(peer_copy.get("id"), Some(&TypedValue::Text(LOWER.into())), "{backend}: stored spelling");
            peer_copy.retain(|key, _| !key.starts_with("g_"));

            store.expunge_gated(MIXED, "owner", Some("erase"), NOW + 500, true, AdjectiveSensitivity::Secret, false).unwrap();
            let events = store.audit_events_for_row(sibling_id).unwrap();
            let tombstone = events.iter().find(|event| event.verb == "tombstone").unwrap();
            assert_eq!(tombstone.reason.as_deref(), Some("lineage expunge cascade from 0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d"), "{backend}");
            let ledger_ids = StoragePredicate::In(Column::new("erasure_ledger", "drawer_id"), spellings());
            let ledger = raw.row_store().query("erasure_ledger", Some(&ledger_ids), &[], None, None).unwrap();
            assert_eq!(ledger.len(), 1, "{backend}: one ledger row");
            assert_eq!(ledger[0].get("drawer_id"), Some(&TypedValue::Text(LOWER.into())), "{backend}: ledger keeps stored spelling");

            assert_eq!(raw.row_store().delete("drawers", &drawer_ids).unwrap(), 1, "{backend}: remove held row");
            assert!(raw.row_store().query("drawers", Some(&drawer_ids), &[], None, None).unwrap().is_empty(), "{backend}: ledger alone");
            let inbound = InboundSyncStorage::new(raw.clone(), std::sync::Arc::new(|| NOW));
            for spelling in [UPPER, LOWER] {
                let mut copy = peer_copy.clone();
                copy.insert("id".into(), TypedValue::Text(spelling.into()));
                let result = inbound.row_store().insert_sync("drawers", copy);
                assert!(matches!(&result, Err(StorageError::ConstraintViolation { detail })
                    if detail == "R-7: a write to an erased drawer is refused"),
                    "{backend}, {spelling}: expected R-7 refusal, got {result:?}");
                assert!(raw.row_store().query("drawers", Some(&drawer_ids), &[], None, None).unwrap().is_empty(),
                    "{backend}, {spelling}: no drawer row returns");
            }
        });
        if result.is_err() {
            failures.push(backend);
        }
    }
    assert!(failures.is_empty(), "backend legs failed: {failures:?}");
}
