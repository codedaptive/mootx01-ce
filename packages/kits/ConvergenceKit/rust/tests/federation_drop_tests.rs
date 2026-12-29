// codechi:test rit
// federation_drop_tests.rs
//
// Lifecycle contracts for a FederationSyncEngine that is dropped while enabled.
//
//   1. dropped_enabled_engine_stops_capturing_writes: dropping an enabled engine
//      without disable() stops its observer workers, so a later write to the
//      storage the engine held does not reach _fed_outbox.
//   2. disable_then_drop_is_idempotent: disable() followed by drop returns
//      without hanging or panicking (double-stop safety).
//   3. reenabled_same_engine_captures_writes: disable() leaves the observer stop
//      flag set, so enable() on the same engine instance must clear it before it
//      starts new workers. A write after the second enable reaches _fed_outbox.
//
// Each observer worker holds its own Arc<dyn Storage>, so its channel never
// disconnects on its own. Only the observer stop flag ends the worker.

use std::collections::BTreeMap;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use persistence_kit::{
    inmemory::InMemoryStorage, ColumnDeclaration, ColumnType, SchemaDeclaration, Storage,
    TableDeclaration, TypedValue,
};
use convergence_kit::{
    ConflictPolicy, FederationRelay, FederationSyncEngine, LocalIdentity, SyncDirection,
    SyncEngine, SyncManifest, SyncedTable,
};
use uuid::Uuid;

// ----- helpers ---------------------------------------------------------------

fn make_storage() -> Arc<dyn Storage> {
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

fn manifest() -> SyncManifest {
    SyncManifest::new(
        "test-kit",
        1,
        "zone-test",
        vec![SyncedTable::new("items", "id")
            .with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(ConflictPolicy::LastWriterWinsByHLC)],
    )
}

/// Write a row directly through the storage backend. The observer captures it.
fn write_row(storage: &Arc<dyn Storage>, row_id: Uuid, note: &str) {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(row_id));
    values.insert("note".to_string(), TypedValue::Text(note.to_string()));
    storage
        .row_store()
        .upsert("items", values, &["id".to_string()])
        .expect("upsert row");
}

/// Count rows in the durable _fed_outbox table.
fn outbox_count(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count("_fed_outbox", None).expect("count _fed_outbox")
}

/// Poll the durable outbox every 20 ms until it holds `want` entries. The 30 s
/// deadline only bounds a failure. Returns the last count observed.
fn poll_outbox_count(storage: &Arc<dyn Storage>, want: usize) -> usize {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let n = outbox_count(storage);
        if n == want || Instant::now() >= deadline {
            return n;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// ----- 1. drop stops capture -------------------------------------------------

/// Dropping an enabled engine without disable() stops its observer workers.
/// Row A is captured while the engine is alive. After the drop, row B must not
/// be appended to _fed_outbox, so the count stays at 1.
#[test]
fn dropped_enabled_engine_stops_capturing_writes() {
    let storage = make_storage();
    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()),
        Arc::new(FederationRelay::new()),
    );
    engine.enable(manifest(), storage.clone()).unwrap();

    write_row(&storage, Uuid::new_v4(), "row-a");
    let captured = poll_outbox_count(&storage, 1);
    assert_eq!(captured, 1, "observer must capture row A while the engine is enabled");

    // Drop with no disable() call.
    drop(engine);

    write_row(&storage, Uuid::new_v4(), "row-b");
    // A bounded wait, not a drain wait: after the drop no observer worker
    // exists to drain, and that absence is what this test proves. The wait
    // gives a worker that wrongly survived time to append row B.
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        outbox_count(&storage),
        1,
        "a dropped engine must not keep capturing writes into _fed_outbox"
    );
}

// ----- 2. disable then drop is idempotent ------------------------------------

/// After disable() has stopped and joined the observer workers, the drop that
/// follows must find nothing left to stop. It must return without hanging or
/// panicking. The engine runs on its own thread, so a hang is reported as a
/// test failure rather than stalling the test binary.
#[test]
fn disable_then_drop_is_idempotent() {
    let (done_tx, done_rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let storage = make_storage();
        let mut engine = FederationSyncEngine::new(
            Arc::new(LocalIdentity::generate()),
            Arc::new(FederationRelay::new()),
        );
        engine.enable(manifest(), storage).unwrap();
        engine.disable().unwrap();
        drop(engine);
        let _ = done_tx.send(());
    });
    match done_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(()) => {}
        Err(RecvTimeoutError::Timeout) => {
            panic!("enable, disable and drop did not return within 5 s")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("engine thread panicked before drop returned")
        }
    }
}

// ----- 3. re-enable on the same instance captures again ----------------------

/// disable() sets the observer stop flag and leaves it set. Row A is captured on
/// the first enable. After disable() and a second enable() of the same engine
/// instance, row B must be captured too, so the count reaches 2. Workers that
/// start with the flag still set would exit at once and never capture row B.
#[test]
fn reenabled_same_engine_captures_writes() {
    let storage = make_storage();
    let mut engine = FederationSyncEngine::new(
        Arc::new(LocalIdentity::generate()),
        Arc::new(FederationRelay::new()),
    );
    engine.enable(manifest(), storage.clone()).unwrap();

    write_row(&storage, Uuid::new_v4(), "row-a");
    let captured = poll_outbox_count(&storage, 1);
    assert_eq!(captured, 1, "observer must capture row A on the first enable");

    engine.disable().unwrap();
    engine.enable(manifest(), storage.clone()).unwrap();

    write_row(&storage, Uuid::new_v4(), "row-b");
    let captured = poll_outbox_count(&storage, 2);
    assert_eq!(
        captured, 2,
        "a re-enabled engine must capture writes into _fed_outbox again"
    );

    engine.disable().unwrap();
}
