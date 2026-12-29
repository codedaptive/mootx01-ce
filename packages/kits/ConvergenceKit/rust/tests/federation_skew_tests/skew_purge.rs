// codechi:test rit
use std::sync::Arc;
use convergence_kit::{FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::support::{
    make_storage, manifest_v1, manifest_v2, pair_engines, record_v1_delete, record_v1_insert,
    record_v2,
};

/// Swift twin: FederationTombstoneRetentionTests.fedNewerSkewEntrySurvives.
#[test]
fn fed_newer_skew_entry_survives() {
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    let storage = make_storage();
    sender.enable(manifest_v2(), make_storage()).unwrap();
    receiver.enable(manifest_v1(), storage.clone()).unwrap();
    pair_engines(&mut sender, &mut receiver);

    let key = Uuid::new_v4();
    sender.enqueue(record_v1_insert(key, 500)).unwrap();
    sender.push().unwrap();
    assert_eq!(receiver.pull().unwrap().pulled, 1);
    let mut held = record_v2(key);
    held.hlc = HLC { physical_time: 2000, logical_count: 0, node_id: 1 }.into();
    sender.enqueue(held).unwrap();
    sender.push().unwrap();
    receiver.pull().unwrap();
    assert_eq!(storage.row_store().count("_fed_pending_skew", None).unwrap(), 1);
    sender.enqueue(record_v1_delete(key, 1000)).unwrap();
    sender.push().unwrap();
    assert_eq!(receiver.pull().unwrap().pulled, 1);
    assert_eq!(storage.row_store().count("_fed_pending_skew", None).unwrap(), 1);
}

/// Swift twin: FederationTombstoneRetentionTests.fedNonMatchingRowsUntouched.
#[test]
fn fed_non_matching_rows_untouched() {
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    let storage = make_storage();
    sender.enable(manifest_v2(), make_storage()).unwrap();
    receiver.enable(manifest_v1(), storage.clone()).unwrap();
    pair_engines(&mut sender, &mut receiver);

    let target = Uuid::new_v4();
    let other = Uuid::new_v4();
    for key in [target, other] {
        sender.enqueue(record_v1_insert(key, 500)).unwrap();
    }
    sender.push().unwrap();
    assert_eq!(receiver.pull().unwrap().pulled, 2);
    let mut held = record_v2(other);
    held.hlc = HLC { physical_time: 800, logical_count: 0, node_id: 1 }.into();
    sender.enqueue(held).unwrap();
    sender.push().unwrap();
    receiver.pull().unwrap();
    assert_eq!(storage.row_store().count("_fed_pending_skew", None).unwrap(), 1);
    sender.enqueue(record_v1_delete(target, 1000)).unwrap();
    sender.push().unwrap();
    assert_eq!(receiver.pull().unwrap().pulled, 1);
    assert_eq!(storage.row_store().count("_fed_pending_skew", None).unwrap(), 1);
}

// ─── test 5: purge_interplay ───────────────────────────────────────────────────

/// When a tombstone is applied via RemoteWins, older-HLC skew-queue
/// entries for the same (table, row_key) are purged.
///
/// Scenario:
///   1. A pushes a future-schema record for row_key=uuid1 at HLC=100, schema=2.
///   2. B (schema=1) pulls → record held in queue (HLC=100, schema=2).
///   3. A pushes a same-schema DELETE tombstone for the same row_key at HLC=200.
///   4. B pulls the tombstone → applied via RemoteWins tombstone arm →
///      fed_skew_delete_older_than purges the held entry (HLC 100 < 200).
///   5. Queue is empty after step 4.
#[test]
fn purge_interplay() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    let storage_b = make_storage();

    // B is at schema_version=1 (RemoteWins so tombstone applies unconditionally).
    engine_a.enable(manifest_v2(), make_storage()).unwrap();
    engine_b.enable(manifest_v1(), storage_b.clone()).unwrap();
    pair_engines(&mut engine_a, &mut engine_b);

    let row_key = Uuid::new_v4();

    // Step 1-2: push future-schema record; B holds it.
    engine_a.enqueue(record_v2(row_key)).unwrap();  // HLC=100, schema=2
    engine_a.push().unwrap();
    let receipt1 = engine_b.pull().unwrap();
    assert_eq!(receipt1.pulled, 0, "future-schema record must be held, not applied");

    let row_store = storage_b.row_store();
    assert_eq!(
        row_store.count("_fed_pending_skew", None).unwrap(), 1,
        "one record should be in queue after step 2"
    );

    // Step 3-4: push a same-schema tombstone for the same row at a higher HLC.
    engine_a.enqueue(record_v1_delete(row_key, 200)).unwrap();  // HLC=200, schema=1
    engine_a.push().unwrap();
    let receipt2 = engine_b.pull().unwrap();
    assert_eq!(receipt2.pulled, 1, "tombstone must be applied (pulled==1)");

    // Step 5: queue must be empty — the held entry (HLC=100) was purged because
    // 100 < 200 (tombstone HLC).
    let skew_after = row_store
        .count("_fed_pending_skew", None)
        .expect("count after purge");
    assert_eq!(skew_after, 0, "skew queue must be empty after tombstone purge");
}
