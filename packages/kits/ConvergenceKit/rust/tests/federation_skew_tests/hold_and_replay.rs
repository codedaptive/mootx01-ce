// codechi:test rit
use std::sync::Arc;
use convergence_kit::{
    FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine, SyncEventKind, SyncRecord,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::support::{make_storage, manifest_v1, manifest_v2, pair_engines, record_v1_insert, record_v2};

// ─── test 1: hold_then_replay_after_version_bump ───────────────────────────────

/// Engine A at schema_version=2 pushes a record to Engine B at schema_version=1.
/// B holds the record (does not apply it). After B is disabled and re-enabled
/// at schema_version=2, the held record is replayed and appears in "drawers".
#[test]
fn hold_then_replay_after_version_bump() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    let storage_b = make_storage();

    engine_a.enable(manifest_v2(), make_storage()).unwrap();
    engine_b.enable(manifest_v1(), storage_b.clone()).unwrap();
    pair_engines(&mut engine_a, &mut engine_b);

    let row_key = Uuid::new_v4();
    engine_a.enqueue(record_v2(row_key)).unwrap();
    engine_a.push().unwrap();

    // B pulls: record is future-schema, so it is held (not applied).
    let receipt = engine_b.pull().unwrap();
    assert_eq!(receipt.pulled, 0,  "future-schema record must NOT be applied");
    assert_eq!(receipt.conflicts, 0, "future-schema record must NOT count as conflict");

    // Verify the record is in the skew queue.
    let row_store = storage_b.row_store();
    let held_count = row_store
        .count("_fed_pending_skew", None)
        .expect("count _fed_pending_skew");
    assert_eq!(held_count, 1, "one record should be held in the skew queue");

    // Also verify the row has NOT been applied to "drawers" yet.
    let drawers_count = row_store.count("drawers", None).expect("count drawers");
    assert_eq!(drawers_count, 0, "drawers must be empty before schema upgrade");

    // Re-enable B at schema_version=2 — triggers drain-and-replay.
    engine_b.disable().unwrap();
    engine_b.enable(manifest_v2(), storage_b.clone()).unwrap();

    // The held record should now be applied to "drawers".
    let drawers_count_after = row_store.count("drawers", None).expect("count drawers after replay");
    assert_eq!(drawers_count_after, 1, "replayed record must appear in drawers");

    // The skew queue should be empty after successful replay.
    let skew_count_after = row_store
        .count("_fed_pending_skew", None)
        .expect("count _fed_pending_skew after replay");
    assert_eq!(skew_count_after, 0, "skew queue must be empty after successful replay");
}

// ─── test 2: downgrade_rejected ────────────────────────────────────────────────

/// A record from a sender at schema_version=1 arriving at a receiver at
/// schema_version=2 (i.e. the sender is BEHIND) must be rejected as a conflict,
/// NOT held in the skew queue.
#[test]
fn downgrade_rejected() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    let storage_b = make_storage();

    engine_a.enable(manifest_v1(), make_storage()).unwrap();
    engine_b.enable(manifest_v2(), storage_b.clone()).unwrap();
    pair_engines(&mut engine_a, &mut engine_b);

    let row_key = Uuid::new_v4();
    engine_a.enqueue(record_v1_insert(row_key, 50)).unwrap();
    engine_a.push().unwrap();

    let receipt = engine_b.pull().unwrap();
    // Downgrade record must be rejected as a conflict.
    assert_eq!(receipt.conflicts, 1, "downgrade record must count as conflict");
    assert_eq!(receipt.pulled, 0, "downgrade record must NOT be applied");

    // Must NOT be in the skew queue (queue is for future-schema, not old-schema).
    let row_store = storage_b.row_store();
    let held_count = row_store
        .count("_fed_pending_skew", None)
        .expect("count _fed_pending_skew");
    assert_eq!(held_count, 0, "downgrade record must NOT be placed in skew queue");
}

// ─── test 3: cap_eviction ──────────────────────────────────────────────────────

/// Enqueuing more than 512 future-schema records triggers oldest-eviction so
/// the queue is capped at exactly FED_SKEW_QUEUE_CAP (512).
///
/// Push 513 records from A (schema_version=2) to B (schema_version=1).
/// After pull completes, count the queue; it must be exactly 512.
#[test]
fn cap_eviction() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    let storage_b = make_storage();

    engine_a.enable(manifest_v2(), make_storage()).unwrap();
    engine_b.enable(manifest_v1(), storage_b.clone()).unwrap();
    pair_engines(&mut engine_a, &mut engine_b);

    // 513 distinct rows are the minimum that crosses the 512-entry cap.
    // Increasing HLCs give the outbound batch a deterministic order.
    for i in 0i64..513 {
        let r = SyncRecord::new(
            "drawers",
            SyncEventKind::Insert,
            Uuid::new_v4(),
            None,
            HLC { physical_time: i + 1, logical_count: 0, node_id: 1 },
            2, // future schema
            "test-kit",
        );
        engine_a.enqueue(r).unwrap();
    }
    engine_a.push().unwrap();
    engine_b.pull().unwrap();

    let row_store = storage_b.row_store();
    let held_count = row_store
        .count("_fed_pending_skew", None)
        .expect("count _fed_pending_skew");
    assert_eq!(held_count, 512, "skew queue must be capped at 512 after 513 enqueues");
}
