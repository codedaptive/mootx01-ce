// codechi:test rit
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use convergence_kit::test_support::{
    wait_for_observer_drain, FederationDrainMarker, FederationObserverDrainError,
    DEFAULT_OBSERVER_DRAIN_TIMEOUT,
};
use convergence_kit::{
    FederationRelay, FederationSyncEngine, LocalIdentity, SyncDirection, SyncEngine,
    SyncEventKind, SyncManifest, SyncRecord, SyncedTable,
};
use persistence_kit::{
    inmemory::InMemoryStorage, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage,
    TableDeclaration, TypedValue,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn setup() -> (Arc<dyn Storage>, SyncManifest, FederationSyncEngine) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new(
        "test-kit", 1, vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::new("id", ColumnType::Uuid),
                 ColumnDeclaration::new("note", ColumnType::Text)],
            vec!["id".to_string()],
        )],
    )).unwrap();
    let manifest = SyncManifest::new("test-kit", 1, "zone-test", vec![
        SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional),
    ]);
    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()),
    );
    engine.enable(manifest.clone(), storage.clone()).unwrap();
    (storage, manifest, engine)
}

fn row(key: TypedValue) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), key),
        ("note".to_string(), TypedValue::Text("test".to_string())),
    ])
}

fn marker(key: TypedValue) -> FederationDrainMarker {
    FederationDrainMarker::new("items", "id", row(key))
}

/// Earlier returned writes are queued when the marker is removed.
#[test]
fn drain_wait_returns_after_every_earlier_change_is_queued() {
    let (storage, manifest, _engine) = setup();
    let keys: BTreeSet<Uuid> = (0..3).map(|_| Uuid::new_v4()).collect();
    for key in &keys {
        storage.row_store().upsert("items", row(TypedValue::Uuid(*key)), &["id".to_string()]).unwrap();
    }
    let marker_key = Uuid::new_v4();
    wait_for_observer_drain(&storage, &manifest, &[marker(TypedValue::Uuid(marker_key))],
                            DEFAULT_OBSERVER_DRAIN_TIMEOUT).unwrap();

    let entries = storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap();
    assert_eq!(entries.len(), 3);
    let queued: BTreeSet<Uuid> = entries.iter().map(|entry| {
        assert_eq!(entry.get("table_name"), Some(&TypedValue::Text("items".to_string())));
        match entry.get("row_key") {
            Some(TypedValue::Text(value)) => Uuid::parse_str(value).unwrap(),
            other => panic!("unexpected row key: {other:?}"),
        }
    }).collect();
    assert_eq!(queued, keys);
    assert!(!queued.contains(&marker_key));
}

/// With two push-eligible tables and a `PullOnly` table that takes no marker,
/// one wait covers the earlier writes of both push-eligible tables.
#[test]
fn drain_wait_drains_every_push_eligible_table() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let table = |name: &str| TableDeclaration::new(
        name,
        vec![ColumnDeclaration::new("id", ColumnType::Uuid),
             ColumnDeclaration::new("note", ColumnType::Text)],
        vec!["id".to_string()],
    );
    storage.open(&SchemaDeclaration::new(
        "test-kit", 1, vec![table("items"), table("notes"), table("inbound")],
    )).unwrap();
    let manifest = SyncManifest::new("test-kit", 1, "zone-test", vec![
        SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional),
        SyncedTable::new("notes", "id").with_direction(SyncDirection::PushOnly),
        SyncedTable::new("inbound", "id").with_direction(SyncDirection::PullOnly),
    ]);
    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()),
    );
    engine.enable(manifest.clone(), storage.clone()).unwrap();

    let mut expected: BTreeSet<(String, Uuid)> = BTreeSet::new();
    for (name, count) in [("items", 2), ("notes", 3)] {
        for _ in 0..count {
            let key = Uuid::new_v4();
            storage.row_store().upsert(name, row(TypedValue::Uuid(key)), &["id".to_string()]).unwrap();
            expected.insert((name.to_string(), key));
        }
    }
    let item_marker = Uuid::new_v4();
    let note_marker = Uuid::new_v4();
    wait_for_observer_drain(&storage, &manifest, &[
        FederationDrainMarker::new("items", "id", row(TypedValue::Uuid(item_marker))),
        FederationDrainMarker::new("notes", "id", row(TypedValue::Uuid(note_marker))),
    ], DEFAULT_OBSERVER_DRAIN_TIMEOUT).unwrap();

    let entries = storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap();
    assert_eq!(entries.len(), 5);
    let queued: BTreeSet<(String, Uuid)> = entries.iter().map(|entry| {
        let table = match entry.get("table_name") {
            Some(TypedValue::Text(value)) => value.clone(),
            other => panic!("unexpected table name: {other:?}"),
        };
        match entry.get("row_key") {
            Some(TypedValue::Text(value)) => (table, Uuid::parse_str(value).unwrap()),
            other => panic!("unexpected row key: {other:?}"),
        }
    }).collect();
    assert_eq!(queued, expected);
    assert!(queued.iter().all(|(_, key)| *key != item_marker && *key != note_marker));
}

/// A missing push-eligible table is refused before key validation or writes.
#[test]
fn drain_wait_refuses_a_manifest_table_without_a_marker() {
    let (storage, mut manifest, _engine) = setup();
    manifest.tables.push(SyncedTable::new("missing", "id").with_direction(SyncDirection::PushOnly));
    let result = wait_for_observer_drain(&storage, &manifest,
        &[marker(TypedValue::Text("not-a-uuid".to_string()))], DEFAULT_OBSERVER_DRAIN_TIMEOUT);
    assert!(matches!(result, Err(FederationObserverDrainError::MissingMarker { table }) if table == "missing"));
    assert_eq!(storage.row_store().count("items", None).unwrap(), 0);
    assert_eq!(storage.row_store().count("_fed_outbox", None).unwrap(), 0);
}

/// An invalid marker key refuses the whole batch without writing earlier markers.
#[test]
fn drain_wait_refuses_a_non_uuid_marker_key() {
    let (storage, manifest, _engine) = setup();
    let markers = [marker(TypedValue::Uuid(Uuid::new_v4())),
                   marker(TypedValue::Text("not-a-uuid".to_string()))];
    let result = wait_for_observer_drain(&storage, &manifest, &markers, DEFAULT_OBSERVER_DRAIN_TIMEOUT);
    assert!(matches!(result, Err(FederationObserverDrainError::MarkerKeyNotUuid { table }) if table == "items"));
    assert_eq!(storage.row_store().count("items", None).unwrap(), 0);
    assert_eq!(storage.row_store().count("_fed_outbox", None).unwrap(), 0);
}

/// A queued marker is refused without changing the row or existing outbox entry.
#[test]
fn drain_wait_refuses_a_marker_key_already_queued() {
    let (storage, manifest, mut engine) = setup();
    let key = Uuid::new_v4();
    engine.enqueue(SyncRecord::new("items", SyncEventKind::Update, key, None,
        HLC::new(1000, 0, 1), 1, "test-kit")).unwrap();
    let before = storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap();
    assert_eq!(before.len(), 1);
    let markers = [marker(TypedValue::Uuid(Uuid::new_v4())), marker(TypedValue::Uuid(key))];
    let result = wait_for_observer_drain(&storage, &manifest, &markers, DEFAULT_OBSERVER_DRAIN_TIMEOUT);
    assert!(matches!(result, Err(FederationObserverDrainError::MarkerAlreadyQueued { table }) if table == "items"));
    assert_eq!(storage.row_store().count("items", None).unwrap(), 0);
    let after = storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].values, before[0].values);
}

/// Without an observer the marker is not shipped and the wait times out.
#[test]
fn drain_wait_times_out_when_the_marker_is_not_shipped() {
    let (storage, manifest, mut engine) = setup();
    engine.disable().unwrap();
    let result = wait_for_observer_drain(&storage, &manifest,
        &[marker(TypedValue::Uuid(Uuid::new_v4()))], Duration::from_millis(100));
    assert!(matches!(result, Err(FederationObserverDrainError::TimedOut { table }) if table == "items"));
    assert_eq!(storage.row_store().count("items", None).unwrap(), 1);
    assert_eq!(storage.row_store().count("_fed_outbox", None).unwrap(), 0);
}
