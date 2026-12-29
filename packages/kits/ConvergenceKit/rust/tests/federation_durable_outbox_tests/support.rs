use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use persistence_kit::{
    inmemory::InMemoryStorage, Column, ColumnDeclaration, ColumnType, SchemaDeclaration,
    Storage, StoragePredicate, TableDeclaration, TypedValue,
};
use convergence_kit::{
    ConflictPolicy, FederationSyncEngine, LocalIdentity, Relay, SyncDirection, SyncEngine,
    SyncManifest, SyncRecord, SyncValueBox, SyncedTable,
};
use convergence_kit::test_support::{
    wait_for_observer_drain, FederationDrainMarker, DEFAULT_OBSERVER_DRAIN_TIMEOUT,
};
use uuid::Uuid;

// ---- Shared helpers ----------------------------------------------------------

pub(super) fn make_storage() -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let schema = SchemaDeclaration::new(
        "test-kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::new("id", ColumnType::Uuid),
                ColumnDeclaration::new("note", ColumnType::Text),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open items schema");
    storage
}

pub(super) fn manifest() -> SyncManifest {
    SyncManifest::new(
        "test-kit",
        1,
        "zone-test",
        vec![SyncedTable::new("items", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::LastWriterWinsByHLC)],
    )
}

/// Make an engine pair backed by `relay`. Both engines are enabled and
/// symmetrically paired before returning.
pub(super) fn make_pair(
    relay: Arc<dyn Relay>,
    storage_a: Arc<dyn Storage>,
    storage_b: Arc<dyn Storage>,
) -> (FederationSyncEngine, FederationSyncEngine) {
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());
    engine_a.enable(manifest(), storage_a).unwrap();
    engine_b.enable(manifest(), storage_b).unwrap();
    let family = convergence_kit::HyperplaneFamilySpec::new(0xABCD_1234u64);
    engine_a.pair(&engine_b, family).unwrap();
    engine_b.pair(&engine_a, family).unwrap();
    (engine_a, engine_b)
}

pub(super) fn write_row(storage: &Arc<dyn Storage>, row_id: Uuid, note: &str) {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(row_id));
    values.insert("note".to_string(), TypedValue::Text(note.to_string()));
    storage
        .row_store()
        .upsert("items", values, &["id".to_string()])
        .expect("upsert row");
}

/// The row's `note`, or `None` when the row is absent. A read error fails the
/// test rather than reading as absence.
pub(super) fn row_note(storage: &Arc<dyn Storage>, row_id: Uuid) -> Option<String> {
    let pred = StoragePredicate::Eq(
        Column::new("items", "id"),
        TypedValue::Uuid(row_id),
    );
    let rows = storage.row_store().query("items", Some(&pred), &[], None, None).expect("query items");
    match rows.into_iter().next()?.get("note")? {
        TypedValue::Text(s) => Some(s.clone()),
        _ => None,
    }
}

/// Count rows in the durable _fed_outbox table.
pub(super) fn outbox_count(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count("_fed_outbox", None).expect("count _fed_outbox")
}

/// Poll every 20 ms until the outbox holds at least `min` entries. The 30 s
/// deadline only bounds a failure.
pub(super) fn wait_for_outbox(storage: &Arc<dyn Storage>, min: usize) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if outbox_count(storage) >= min { return; }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Push from engine, sleeping 10 ms between tries, until it reports a non-zero
/// pushed count. The 30 s deadline only bounds a failure.
pub(super) fn push_until_nonzero(engine: &mut FederationSyncEngine) -> usize {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let pushed = engine.push().unwrap().pushed;
        if pushed > 0 || Instant::now() >= deadline { return pushed; }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Wait until the observer worker of the engine enabled on `storage` has
/// handled every write that returned before this call, so an empty outbox
/// afterwards means those writes were not queued. The marker row stays in
/// `items`; its outbox entry is removed.
pub(super) fn drain_observers(storage: &Arc<dyn Storage>) {
    let mut marker: BTreeMap<String, TypedValue> = BTreeMap::new();
    marker.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
    marker.insert("note".to_string(), TypedValue::Text("drain-marker".to_string()));
    wait_for_observer_drain(storage, &manifest(), &[FederationDrainMarker::new("items", "id", marker)],
                            DEFAULT_OBSERVER_DRAIN_TIMEOUT)
        .expect("drain the observer workers");
}

/// Poll every 10 ms until an `_fed_outbox` entry's record carries `note`.
/// The 30 s deadline only bounds a failure.
pub(super) fn wait_for_queued_note(storage: &Arc<dyn Storage>, note: &str) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let entries = storage.row_store().query("_fed_outbox", None, &[], None, None).expect("query _fed_outbox");
        let queued = entries.iter().any(|entry| match entry.get("payload") {
            Some(TypedValue::Blob(payload)) => serde_json::from_slice::<SyncRecord>(payload)
                .expect("decode the queued record")
                .values
                .is_some_and(|values| matches!(values.entries.get("note"), Some(SyncValueBox::Text(text)) if text == note)),
            _ => false,
        });
        if queued { return; }
        assert!(Instant::now() < deadline, "no queued entry carries note {note}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
