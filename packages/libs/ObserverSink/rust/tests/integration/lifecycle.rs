// lifecycle.rs
//
// StatsStore lifecycle: created -> opened -> closed (closed is terminal).
//
// Every public I/O method refuses unless the store is opened, with the one typed refusal
// `StorageError::BackendUnavailable { reason: StatsStore::NOT_OPEN_REASON }`, identified by
// `StatsStore::is_not_open_refusal`. A second open() on an opened store is the same idempotent
// open; open() after close() refuses. These are the store cases of OBSERVERSINK_SPEC §9 item 18;
// the Swift port runs the same cases under camelCase names (the close case is
// `closeWaitsForInFlightCalls` there). The sink case lives in
// tests/integration/sink_tests.rs, where it reads the sink counters the `test-seams` feature
// exposes. Vector 5, which opens no store, is the unit test
// in tests/lifecycle_unit.rs.

use observer_sink::{ObserverSinkError, StatsStore};
use persistence_kit::StorageError;
use std::collections::BTreeMap;

/// Create a temporary SQLite path for each test (unique per-test UUID in the name).
fn make_temp_path() -> String {
    let id = uuid::Uuid::new_v4();
    std::env::temp_dir()
        .join(format!("observer-sink-lifecycle-{id}.sqlite"))
        .to_string_lossy()
        .to_string()
}

/// Assert that `result` is the not-open refusal: the predicate accepts it, and it is
/// exactly `BackendUnavailable` carrying `StatsStore::NOT_OPEN_REASON`.
/// `T` carries no `Debug` bound because `MetricRow` does not implement it.
fn assert_refused<T>(result: Result<T, StorageError>, what: &str) {
    let err = match result {
        Ok(_) => panic!("{what}: expected the not-open refusal, got Ok"),
        Err(e) => e,
    };
    assert!(
        StatsStore::is_not_open_refusal(&err),
        "{what}: is_not_open_refusal returned false for {err:?}"
    );
    match &err {
        StorageError::BackendUnavailable { reason } => {
            assert_eq!(reason, StatsStore::NOT_OPEN_REASON, "{what}: wrong refusal reason");
        }
        other => panic!("{what}: expected BackendUnavailable, got {other:?}"),
    }
}

/// One metric's worth of tags for the insert calls.
fn tags() -> BTreeMap<String, String> {
    let mut t = BTreeMap::new();
    t.insert("kit".to_string(), "LifecycleTest".to_string());
    t
}

// ─────────────────────────────────────────────────────────────────────────────
// Vector 1: every public I/O method refuses before open()
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn every_public_io_method_refuses_before_open() {
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    let ts = 1_700_000_000.0;

    // is_monitoring_enabled must refuse, not answer Ok(false) or Ok(true).
    assert_refused(store.is_monitoring_enabled(), "is_monitoring_enabled");
    assert_refused(store.set_monitoring_enabled(false), "set_monitoring_enabled");
    assert_refused(
        store.insert_metric("lifecycle.metric", 1.0, &tags(), ts, "dropbox-a"),
        "insert_metric",
    );
    assert_refused(
        store.insert_event("created", 1, "row-1", "estate-a", ts, "dropbox-a"),
        "insert_event",
    );
    assert_refused(
        store.write_topology_snapshot("estate-a", ts, "{}", Some("fp")),
        "write_topology_snapshot",
    );
    assert_refused(
        store.write_topology_snapshot_bytes("estate-a", ts, b"{}", Some("fp")),
        "write_topology_snapshot_bytes",
    );
    assert_refused(store.latest_topology_snapshot(Some("estate-a")), "latest_topology_snapshot");
    assert_refused(store.load_topology_fingerprint("estate-a"), "load_topology_fingerprint");
    assert_refused(store.query_metrics(None), "query_metrics");
    assert_refused(
        store.query_metrics_by_names(&["lifecycle.metric"], None, Some(10)),
        "query_metrics_by_names",
    );
    assert_refused(
        store.query_latest_metrics_by_names_and_dropboxes(&["lifecycle.metric"], &["dropbox-a"]),
        "query_latest_metrics_by_names_and_dropboxes",
    );
    assert_refused(store.count_metrics(), "count_metrics");
    assert_refused(
        store.query_metric_aggregates_by_dropbox(&["dropbox-a"]),
        "query_metric_aggregates_by_dropbox",
    );
    assert_refused(store.query_events(None), "query_events");
    assert_refused(store.delete_metrics_before(ts, ts), "delete_metrics_before");
    assert_refused(store.delete_events_before(ts, ts), "delete_events_before");
    assert_refused(store.storage_stats(ts as i64), "storage_stats");

    // Once opened, the refused insert left nothing behind.
    store.open().expect("open");
    assert_eq!(store.count_metrics().expect("count_metrics"), 0);
    store.close().expect("close");
}

// ─────────────────────────────────────────────────────────────────────────────
// Vector 2: an unopened instance on an existing, populated store is refused
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn unopened_instance_on_existing_store_is_refused() {
    let path = make_temp_path();
    let store_a = StatsStore::new(&path).expect("StatsStore::new A");
    store_a.open().expect("open A");
    store_a
        .insert_metric("lifecycle.metric", 1.0, &tags(), 1_700_000_000.0, "dropbox-a")
        .expect("insert A");

    // B shares A's file but never declares its schema with open(): it must not read A's tables.
    let store_b = StatsStore::new(&path).expect("StatsStore::new B");
    assert_refused(store_b.is_monitoring_enabled(), "B is_monitoring_enabled");
    assert_refused(store_b.query_metrics(None), "B query_metrics");
    assert_refused(store_b.count_metrics(), "B count_metrics");

    store_a.close().expect("close A");
}

// ─────────────────────────────────────────────────────────────────────────────
// Vector 3: a second open() is idempotent
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn double_open_is_idempotent() {
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("first open");
    store.set_monitoring_enabled(false).expect("set_monitoring_enabled(false)");

    store.open().expect("second open");
    assert!(
        !store.is_monitoring_enabled().expect("is_monitoring_enabled"),
        "a second open() must not reset an operator-set monitoring off"
    );
    store
        .insert_metric("lifecycle.metric", 1.0, &tags(), 1_700_000_000.0, "dropbox-a")
        .expect("insert after second open");
    assert_eq!(store.count_metrics().expect("count_metrics"), 1);
    store.close().expect("close");
}

#[test]
fn reopening_current_store_does_not_run_monitoring_migration() {
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("new store");
    store.open().expect("open store");
    super::conformance::open_gated(&path)
        .execute_batch("UPDATE control SET value = '0' WHERE key = 'monitoring'; UPDATE control SET value = 'default' WHERE key = 'monitoring_source';")
        .expect("prepare control rows");
    store.close().expect("close store");
    drop(store);

    let reopened = StatsStore::new(&path).expect("new store for reopen");
    let before = std::fs::read(&path).expect("read store before open");
    reopened.open().expect("reopen store");
    assert!(!reopened.is_monitoring_enabled().expect("read monitoring"));
    reopened.close().expect("close reopened store");
    drop(reopened);
    assert_eq!(std::fs::read(&path).expect("read store after open"), before);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{path}{suffix}"));
    }
}

#[test]
fn closed_store_refuses_io_and_reopen() {
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("open");
    store.close().expect("close");

    assert_refused(store.is_monitoring_enabled(), "is_monitoring_enabled after close");
    assert_refused(
        store.insert_metric("lifecycle.metric", 1.0, &tags(), 1_700_000_000.0, "dropbox-a"),
        "insert_metric after close",
    );
    match store.open() {
        Err(err @ ObserverSinkError::Storage(_)) => {
            assert!(StatsStore::is_not_open_refusal(&err), "open after close: {err:?}")
        }
        other => panic!("open after close: expected storage refusal, got {other:?}"),
    }
    store.close().expect("second close");
}

#[test]
fn close_with_concurrent_calls_allows_completion_or_refusal() {
    use std::sync::{Arc, Barrier};

    let path = make_temp_path();
    let store = Arc::new(StatsStore::new(&path).expect("new store"));
    store.open().expect("open store");
    let barrier = Arc::new(Barrier::new(6));
    let threads: Vec<_> = (0..5).map(|case| {
        let store = Arc::clone(&store);
        let barrier = Arc::clone(&barrier);
        std::thread::spawn(move || {
            let first = store.count_metrics();
            barrier.wait();
            first.expect("each worker completes a call before close");
            loop {
                let result = match case {
                    0 => store.insert_metric("close.metric", 1.0, &tags(), 1_700_000_000.0, "box"),
                    1 => store.query_metrics(None).map(|_| ()),
                    2 => store.is_monitoring_enabled().map(|_| ()),
                    3 => store.count_metrics().map(|_| ()),
                    _ => store.write_topology_snapshot("estate", 1_700_000_000.0, "{}", None),
                };
                if let Err(err) = result {
                    assert!(StatsStore::is_not_open_refusal(&err), "case {case}: unexpected error {err:?}");
                    break;
                }
            }
        })
    }).collect();
    barrier.wait();
    store.close().expect("close store");
    for thread in threads { thread.join().expect("worker"); }
    assert_refused(store.count_metrics(), "count after close returns");
    drop(store);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{path}{suffix}"));
    }
}
