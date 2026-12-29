// codechi:test rit
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use convergence_kit::{
    ConflictPolicy, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec, LocalIdentity,
    SyncEngine, SyncEventKind, SyncManifest, SyncRecord, SyncValueBox, SyncedTable,
};
use persistence_kit::{
    inmemory::InMemoryStorage, Column, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage,
    StoragePredicate, TableDeclaration, TypedValue,
};
use uuid::Uuid;

fn storage() -> Arc<dyn Storage> {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&SchemaDeclaration::new("projection", 1, vec![TableDeclaration::new(
        "items", vec![
            ColumnDeclaration::new("id", ColumnType::Uuid),
            ColumnDeclaration::new("body", ColumnType::Text),
            ColumnDeclaration::new("score", ColumnType::Float),
        ], vec!["id".into()],
    )])).unwrap();
    storage
}

fn manifest(excluded: &[&str]) -> SyncManifest {
    SyncManifest::new("projection", 1, "zone", vec![
        SyncedTable::new("items", "id")
            .with_conflict_policy(ConflictPolicy::LastWriterWinsByHLC)
            .with_excluded_columns(excluded.iter().copied()),
    ])
}

fn pair(a: Arc<dyn Storage>, b: Arc<dyn Storage>, a_excluded: &[&str], b_excluded: &[&str])
    -> (FederationSyncEngine, FederationSyncEngine)
{
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    sender.enable(manifest(a_excluded), a).unwrap();
    receiver.enable(manifest(b_excluded), b).unwrap();
    sender.pair(&receiver, HyperplaneFamilySpec::new(42)).unwrap();
    receiver.pair(&sender, HyperplaneFamilySpec::new(42)).unwrap();
    (sender, receiver)
}

fn values(id: Uuid, body: &str, score: f64) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".into(), TypedValue::Uuid(id)),
        ("body".into(), TypedValue::Text(body.into())),
        ("score".into(), TypedValue::Float(score)),
    ])
}

fn predicate(id: Uuid) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))
}

/// Waits for the observer to queue `event` for `id` and returns its record.
/// The 30 s deadline only bounds a failure; a queued entry returns at once.
fn queued(storage: &Arc<dyn Storage>, id: Uuid, event: SyncEventKind) -> SyncRecord {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        for row in storage.row_store().query("_fed_outbox", None, &[], None, None).unwrap() {
            if let Some(TypedValue::Blob(payload)) = row.get("payload") {
                let record: SyncRecord = serde_json::from_slice(payload).unwrap();
                if record.row_key == id && record.event == event { return record; }
            }
        }
        assert!(Instant::now() < deadline, "observer did not enqueue {event:?} for {id}");
        std::thread::yield_now();
    }
}

/// Swift twin: FederationInboundProjectionTests.inboundExcludedColumnNotWritten.
#[test]
fn inbound_excluded_column_not_written() {
    let sender_storage = storage();
    let receiver_storage = storage();
    let (mut sender, mut receiver) = pair(sender_storage.clone(), receiver_storage.clone(), &[], &["score"]);
    let id = Uuid::new_v4();
    receiver_storage.row_store().upsert_sync("items", values(id, "", 99.0), &["id".into()]).unwrap();
    sender_storage.row_store().upsert("items", values(id, "Alice", 42.0), &["id".into()]).unwrap();
    queued(&sender_storage, id, SyncEventKind::Insert);
    assert!(sender.push().unwrap().pushed >= 1);
    assert!(receiver.pull().unwrap().pulled >= 1);
    let rows = receiver_storage.row_store().query("items", Some(&predicate(id)), &[], None, None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("body"), Some(&TypedValue::Text("Alice".into())));
    assert_eq!(rows[0].get("score"), Some(&TypedValue::Float(99.0)));
}

/// Swift twin: FederationOutboundProjectionTests.partialExclusionStillEnqueues.
#[test]
fn partial_exclusion_still_enqueues() {
    let sender_storage = storage();
    let (mut sender, mut receiver) = pair(sender_storage.clone(), storage(), &["score"], &["score"]);
    let id = Uuid::new_v4();
    sender_storage.row_store().upsert("items", values(id, "original", 0.5), &["id".into()]).unwrap();
    queued(&sender_storage, id, SyncEventKind::Insert);
    assert!(sender.push().unwrap().pushed >= 1);
    receiver.pull().unwrap();
    sender_storage.row_store().update("items", BTreeMap::from([
        ("body".into(), TypedValue::Text("updated".into())),
        ("score".into(), TypedValue::Float(0.99)),
    ]), &predicate(id)).unwrap();
    let record = queued(&sender_storage, id, SyncEventKind::Update);
    let columns = record.values.unwrap().entries;
    assert!(matches!(columns.get("body"), Some(SyncValueBox::Text(body)) if body == "updated"));
    assert!(!columns.contains_key("score"));
    assert!(sender.push().unwrap().pushed >= 1);
}

/// Swift twin: FederationOutboundProjectionTests.deleteUnaffectedByProjection.
#[test]
fn delete_unaffected_by_projection() {
    let sender_storage = storage();
    let receiver_storage = storage();
    let (mut sender, mut receiver) = pair(sender_storage.clone(), receiver_storage.clone(), &["body", "score"], &["body", "score"]);
    let id = Uuid::new_v4();
    sender_storage.row_store().upsert("items", values(id, "x", 1.0), &["id".into()]).unwrap();
    queued(&sender_storage, id, SyncEventKind::Insert);
    assert!(sender.push().unwrap().pushed >= 1);
    receiver.pull().unwrap();
    assert_eq!(receiver_storage.row_store().count("items", Some(&predicate(id))).unwrap(), 1);
    sender_storage.row_store().delete("items", &predicate(id)).unwrap();
    let tombstone = queued(&sender_storage, id, SyncEventKind::Delete);
    assert_eq!(tombstone.row_key, id);
    assert!(sender.push().unwrap().pushed >= 1);
    assert!(receiver.pull().unwrap().pulled >= 1);
    assert_eq!(receiver_storage.row_store().count("items", Some(&predicate(id))).unwrap(), 0);
}
