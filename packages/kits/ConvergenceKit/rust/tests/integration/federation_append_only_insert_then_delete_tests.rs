// An append-only insert gates a later delete in the same federation pull.
use std::collections::BTreeMap;
use std::sync::Arc;

use convergence_kit::{ConflictPolicy, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec,
    LocalIdentity, SyncEngine, SyncEventKind, SyncManifest, SyncRecord, SyncValueMap, SyncedTable};
use persistence_kit::{inmemory::InMemoryStorage, ColumnDeclaration, ColumnType, SchemaDeclaration,
    Storage, TableDeclaration, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[test]
fn federation_append_only_insert_then_delete_in_one_pull() {
    let mut failed = Vec::new();
    for (label, delete_time, alive, expected_time, deleted) in [
        ("delete@1000", 1000, true, 2000, 0),
        ("delete@3000", 3000, false, 3000, 1),
    ] {
        let result = std::panic::catch_unwind(|| {
            let storage = || -> Arc<dyn Storage> {
                let db = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
                db.open(&SchemaDeclaration::new("test-kit", 1, vec![TableDeclaration::new("items", vec![
                    ColumnDeclaration::new("id", ColumnType::Uuid),
                    ColumnDeclaration::new("note", ColumnType::Text),
                ], vec!["id".into()])])).unwrap();
                db
            };
            let relay = Arc::new(FederationRelay::new());
            let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
            let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
            let receiver_storage = storage();
            let manifest = SyncManifest::new("test-kit", 1, "zone-test", vec![
                SyncedTable::new("items", "id").with_conflict_policy(ConflictPolicy::AppendOnly).with_tombstones(),
            ]);
            sender.enable(manifest.clone(), storage()).unwrap();
            receiver.enable(manifest, receiver_storage.clone()).unwrap();
            sender.pair(&receiver, HyperplaneFamilySpec::new(7)).unwrap();
            receiver.pair(&sender, HyperplaneFamilySpec::new(7)).unwrap();
            // Sweep before the batch so its old literal HLCs survive daily tombstone GC.
            let warm = receiver.pull().unwrap();
            assert_eq!(warm.pulled, 0, "{label}: empty pull");

            let id = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
            let record = |event, time, note: Option<&str>| SyncRecord::new(
                "items", event, id, note.map(|note| SyncValueMap::from_typed(BTreeMap::from([
                    ("id".into(), TypedValue::Uuid(id)),
                    ("note".into(), TypedValue::Text(note.into())),
                ]))), HLC::new(time, 0, 1), 1, "test-kit",
            );
            sender.enqueue(record(SyncEventKind::Insert, 2000, Some("inserted"))).unwrap();
            assert_eq!(sender.push().unwrap().pushed, 1, "{label}: insert push");
            sender.enqueue(record(SyncEventKind::Delete, delete_time, None)).unwrap();
            assert_eq!(sender.push().unwrap().pushed, 1, "{label}: delete push");
            let batch = receiver.pull().unwrap();
            assert_eq!((batch.pulled, batch.conflicts), (2, 0), "{label}: batch pull");
            let rows = receiver_storage.row_store().query("items", None, &[], None, None).unwrap();
            assert_eq!(rows.len(), usize::from(alive), "{label}: row presence");
            let meta = receiver_storage.row_store().query("_fed_sync_meta", None, &[], None, None).unwrap();
            let stamp = meta.iter().find(|row| row.get("primary_key") == Some(&TypedValue::Text(id.to_string())))
                .unwrap_or_else(|| panic!("{label}: missing sync metadata"));
            assert_eq!(stamp.get("sync_hlc_wire"), Some(&TypedValue::Blob(HLC::new(expected_time, 0, 1).wire_bytes().to_vec())), "{label}: sync HLC");
            assert_eq!(stamp.get("is_deleted"), Some(&TypedValue::Int(deleted)), "{label}: deletion flag");
        });
        match result {
            Ok(()) => eprintln!("{label}: PASS"),
            Err(_) => { eprintln!("{label}: FAIL"); failed.push(label); }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
