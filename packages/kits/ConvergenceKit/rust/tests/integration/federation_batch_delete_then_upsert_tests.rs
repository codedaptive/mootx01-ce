// A single Federation pull must gate an upsert against an earlier delete
// in that same inbox drain, including the equal-HLC boundary.
use std::collections::BTreeMap;
use std::sync::Arc;

use convergence_kit::{ConflictPolicy, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec,
    LocalIdentity, SyncEngine, SyncEventKind, SyncManifest, SyncRecord, SyncValueMap, SyncedTable};
use persistence_kit::{inmemory::InMemoryStorage, ColumnDeclaration, ColumnType, SchemaDeclaration,
    Storage, TableDeclaration, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn storage() -> Arc<dyn Storage> {
    let db = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    db.open(&SchemaDeclaration::new("test-kit", 1, vec![TableDeclaration::new("items", vec![
        ColumnDeclaration::new("id", ColumnType::Uuid),
        ColumnDeclaration::new("note", ColumnType::Text),
    ], vec!["id".into()])])).unwrap();
    db
}

fn run_case(policy: ConflictPolicy, upsert_time: i64, alive: bool, label: &str) {
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    let receiver_storage = storage();
    let manifest = SyncManifest::new("test-kit", 1, "zone-test", vec![
        SyncedTable::new("items", "id").with_conflict_policy(policy).with_tombstones(),
    ]);
    sender.enable(manifest.clone(), storage()).unwrap();
    receiver.enable(manifest, receiver_storage.clone()).unwrap();
    sender.pair(&receiver, HyperplaneFamilySpec::new(7)).unwrap();
    receiver.pair(&sender, HyperplaneFamilySpec::new(7)).unwrap();

    let id = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
    let record = |event, time, note: Option<&str>| SyncRecord::new(
        "items", event, id, note.map(|note| SyncValueMap::from_typed(BTreeMap::from([
            ("id".into(), TypedValue::Uuid(id)),
            ("note".into(), TypedValue::Text(note.into())),
        ]))), HLC::new(time, 0, 1), 1, "test-kit",
    );
    sender.enqueue(record(SyncEventKind::Insert, 100, Some("before"))).unwrap();
    assert_eq!(sender.push().unwrap().pushed, 1, "{label}: seed push");
    let seed = receiver.pull().unwrap();
    assert_eq!((seed.pulled, seed.conflicts), (1, 0), "{label}: seed pull");
    let before = receiver_storage.row_store().query("items", None, &[], None, None).unwrap();
    assert_eq!(before.len(), 1, "{label}: pre-batch live row");
    assert_eq!(before[0].get("note"), Some(&TypedValue::Text("before".into())), "{label}");

    // Separate pushes prevent per-row outbox coalescing; FIFO puts D before U.
    sender.enqueue(record(SyncEventKind::Delete, 2000, None)).unwrap();
    assert_eq!(sender.push().unwrap().pushed, 1, "{label}: delete push");
    sender.enqueue(record(SyncEventKind::Insert, upsert_time, Some("after"))).unwrap();
    assert_eq!(sender.push().unwrap().pushed, 1, "{label}: upsert push");
    let batch = receiver.pull().unwrap();
    assert_eq!((batch.pulled, batch.conflicts), (2, 0), "{label}: batch pull");
    let rows = receiver_storage.row_store().query("items", None, &[], None, None).unwrap();
    assert_eq!(rows.len(), usize::from(alive), "{label}: row presence");
    if alive {
        assert_eq!(rows[0].get("note"), Some(&TypedValue::Text("after".into())), "{label}: revived value");
    } else {
        let meta = receiver_storage.row_store().query("_fed_sync_meta", None, &[], None, None).unwrap();
        let tombstone = meta.iter().find(|row| row.get("primary_key") == Some(&TypedValue::Text(id.to_string())))
            .unwrap_or_else(|| panic!("{label}: missing tombstone"));
        assert_eq!(tombstone.get("is_deleted"), Some(&TypedValue::Int(1)), "{label}: tombstone flag");
        assert_eq!(tombstone.get("sync_hlc_wire"), Some(&TypedValue::Blob(HLC::new(2000, 0, 1).wire_bytes().to_vec())), "{label}: tombstone HLC");
    }
}

fn run_rows(policy: ConflictPolicy, equal_alive: bool) {
    let mut failed = Vec::new();
    for (label, time, alive) in [("U < D", 1000, false), ("U == D", 2000, equal_alive), ("U > D", 3000, true)] {
        let result = std::panic::catch_unwind(|| run_case(policy, time, alive, label));
        match result {
            Ok(()) => eprintln!("{policy:?} {label}: PASS"),
            Err(_) => { eprintln!("{policy:?} {label}: FAIL"); failed.push(label); }
        }
    }
    assert!(failed.is_empty(), "{policy:?} failed rows: {failed:?}");
}

#[test]
fn federation_batch_delete_then_upsert_lww() {
    // LWW rejects only U < D, so equality revives.
    run_rows(ConflictPolicy::LastWriterWinsByHLC, true);
}

#[test]
fn federation_batch_delete_then_upsert_append_only() {
    // Append-only with tombstones rejects U <= D.
    run_rows(ConflictPolicy::AppendOnly, false);
}

#[test]
fn federation_batch_delete_then_upsert_field_level_lww() {
    // Field-level LWW rejects only U < D, so equality revives.
    run_rows(ConflictPolicy::FieldLevelLWW, true);
}
