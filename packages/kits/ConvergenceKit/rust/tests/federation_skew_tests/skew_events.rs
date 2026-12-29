// codechi:test rit
use std::sync::Arc;
use convergence_kit::{
    FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine, SyncEvent, SyncEventKind,
    SyncRecord,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::support::{make_storage, manifest_v1, manifest_v2, pair_engines, record_v2};

// ─── test 4: event_emission ────────────────────────────────────────────────────

/// RecordsHeldForMigration fires synchronously inside pull() when future-schema
/// records are held, and again inside enable() when held records still remain
/// after a schema upgrade that does not fully cover them.
#[test]
fn event_emission_during_pull() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    engine_a.enable(manifest_v2(), make_storage()).unwrap();
    engine_b.enable(manifest_v1(), make_storage()).unwrap();
    pair_engines(&mut engine_a, &mut engine_b);

    let rx = engine_b.subscribe();

    let row_key = Uuid::new_v4();
    engine_a.enqueue(record_v2(row_key)).unwrap();
    engine_a.push().unwrap();
    engine_b.pull().unwrap();

    // pull() sends the event before it returns, so it is already in the channel.
    let events: Vec<SyncEvent> = rx.try_iter().collect();

    let held_event = events.iter().find(|e| {
        matches!(e, SyncEvent::RecordsHeldForMigration { .. })
    });
    assert!(
        held_event.is_some(),
        "RecordsHeldForMigration must fire during pull when future-schema records are held; events: {:?}",
        events
    );
    if let Some(SyncEvent::RecordsHeldForMigration { count }) = held_event {
        assert_eq!(*count, 1, "held count must equal enqueued record count");
    }
}

/// RecordsHeldForMigration fires on enable() when records remain held AFTER
/// replay (because they are at a version still higher than the new manifest).
#[test]
fn event_emission_on_reenable_with_still_held() {
    let relay = Arc::new(FederationRelay::new());
    let id_a = Arc::new(LocalIdentity::generate());
    let id_b = Arc::new(LocalIdentity::generate());
    let mut engine_a = FederationSyncEngine::new(id_a, relay.clone());
    let mut engine_b = FederationSyncEngine::new(id_b, relay.clone());

    let storage_b = make_storage();

    // A is at schema_version=3 (two versions ahead).
    let mut manifest_a = manifest_v2();
    manifest_a.schema_version = 3;
    engine_a.enable(manifest_a, make_storage()).unwrap();
    engine_b.enable(manifest_v1(), storage_b.clone()).unwrap();
    pair_engines(&mut engine_a, &mut engine_b);

    // A pushes a schema_version=3 record.
    let r = SyncRecord::new(
        "drawers",
        SyncEventKind::Insert,
        Uuid::new_v4(),
        None,
        HLC { physical_time: 1, logical_count: 0, node_id: 1 },
        3,
        "test-kit",
    );
    engine_a.enqueue(r).unwrap();
    engine_a.push().unwrap();
    engine_b.pull().unwrap();

    // Disable B. Subscribe before re-enable so we catch the on-enable event.
    engine_b.disable().unwrap();
    // subscribe() can be called at any time (before or after enable);
    // it returns a fresh receiver that captures events emitted after this call.
    let rx = engine_b.subscribe();

    // Re-enable B at schema_version=2. The held record (schema_version=3) is
    // still ahead, so fed_skew_drain_ready finds nothing, and still_held=1 → event fires.
    engine_b.enable(manifest_v2(), storage_b.clone()).unwrap();

    // enable() sends the event before it returns, so it is already in the channel.
    let events: Vec<SyncEvent> = rx.try_iter().collect();
    let held_event = events.iter().find(|e| {
        matches!(e, SyncEvent::RecordsHeldForMigration { .. })
    });
    assert!(
        held_event.is_some(),
        "RecordsHeldForMigration must fire on enable() when records remain held; events: {:?}",
        events
    );
}
