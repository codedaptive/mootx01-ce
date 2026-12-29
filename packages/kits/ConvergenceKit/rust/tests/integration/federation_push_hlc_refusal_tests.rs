use std::collections::BTreeMap;
use std::sync::Arc;

use convergence_kit::test_support::seed_hlc_generator;
use convergence_kit::{
    fed_outbound_fence_entries, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec,
    LocalIdentity, SyncEngine, SyncError, SyncEvent, SyncEventKind, SyncManifest, SyncRecord,
    SyncValueMap, SyncedTable,
};
use persistence_kit::{
    inmemory::InMemoryStorage, ColumnDeclaration, ColumnType, IsolationLevel, SchemaDeclaration,
    Storage, TableDeclaration, TypedValue,
};
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

fn storage() -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new(
        "test-kit", 1, vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::new("id", ColumnType::Uuid),
                 ColumnDeclaration::new("note", ColumnType::Text)],
            vec!["id".into()],
        )],
    )).unwrap();
    storage
}

#[test]
fn federation_push_with_exhausted_generator_refuses_and_retains_outbox() {
    // Exercise both a sendable entry and one that a fence pass would purge.
    for fenced in [false, true] {
        let sender_storage = storage();
        let peer_storage = storage();
        let relay = Arc::new(FederationRelay::new());
        let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
        let mut peer = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
        let manifest = SyncManifest::new("test-kit", 1, "zone-test", vec![SyncedTable::new("items", "id")]);
        sender.enable(manifest.clone(), sender_storage.clone()).unwrap();
        peer.enable(manifest, peer_storage.clone()).unwrap();
        sender.pair(&peer, HyperplaneFamilySpec::new(7)).unwrap();
        peer.pair(&sender, HyperplaneFamilySpec::new(7)).unwrap();

        let row_id = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
        let values = BTreeMap::from([
            ("id".into(), TypedValue::Uuid(row_id)),
            ("note".into(), TypedValue::Text("local".into())),
        ]);
        sender.enqueue(SyncRecord::new(
            "items", SyncEventKind::Insert, row_id, Some(SyncValueMap::from_typed(values.clone())),
            HLC::new(100, 2, 3), 1, "test-kit",
        )).unwrap();
        let before = sender_storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap();
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].get("row_key"), Some(&TypedValue::Text(row_id.to_string())));
        let Some(TypedValue::Blob(payload)) = before[0].get("payload") else { panic!("outbox payload must be a blob") };
        let record: SyncRecord = serde_json::from_slice(payload).unwrap();
        assert_eq!(record.row_key, row_id);
        assert_eq!(record.values.unwrap().into_typed().unwrap(), values);

        if fenced {
            sender_storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                assert_eq!(fed_outbound_fence_entries(txn, "items", &[row_id])?, 1);
                Ok(())
            }).unwrap();
        }
        let events = sender.subscribe();
        seed_hlc_generator(&sender, HLCGenerator::with_state(3, i64::MAX, i32::MAX));
        assert!(matches!(sender.push(), Err(SyncError::HlcCounterExhausted)));
        let after = sender_storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap();
        assert_eq!(after.len(), 1, "refusal must retain the queued entry (fenced={fenced})");
        assert_eq!(after[0].get("id"), before[0].get("id"));
        assert_eq!(after[0].get("payload"), before[0].get("payload"));
        let receipt = peer.pull().unwrap();
        assert_eq!(receipt.pulled, 0);
        assert_eq!(receipt.conflicts, 0);
        assert_eq!(peer_storage.row_store().count("items", None).unwrap(), 0);
        assert!(!events.try_iter().any(|event| matches!(event, SyncEvent::PushCompleted { .. })));
    }
}
