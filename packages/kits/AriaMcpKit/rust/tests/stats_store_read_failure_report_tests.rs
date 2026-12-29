// codechi:test rit
//! A failed StatsStore read keeps the fallback its caller's type forces and is reported
//! (S-197, S-205).
//!
//! `GovernorTopologySink` (NeuronKit) returns `Option` and `bool`, and
//! `MonitoringControl::read` returns `Option<bool>`, so a failed read cannot propagate.
//! The fallback stays as it was (fingerprint and snapshot `None`, the topology gate open,
//! the monitoring read `None`) and the error goes to the injected reporter exactly once.
//! A successful read returns the real value and reports nothing.
//!
//! The failure vector: a file-backed `StatsStore` is opened, then a table it reads is
//! dropped through a second connection, so the next read fails with "no such table".
//! `topology_snapshots` breaks the fingerprint and snapshot reads; `control` breaks the
//! monitoring reads.

use std::sync::{Arc, Mutex};

use crate::scratch::ScratchDir;

use aria_mcp::governor_topology_adapter::{StatsStoreReadFailureReport, StatsStoreTopologySink};
use aria_mcp::monitoring_control::{MonitoringControl, StatsStoreMonitoringControl};
use neuron_kit::governor_topology_sink::GovernorTopologySink;
use observer_sink::StatsStore;

/// The estate key the topology reads are made under. Any text serves: the
/// failure comes from the dropped table, not from the key.
const ESTATE_KEY: &str = "0F5E1C9A-6B2D-4E7F-8A13-2C4D5E6F7A8B";

/// An opened file-backed store, with the scratch directory that owns its file.
fn opened_store(prefix: &str) -> (ScratchDir, String, Arc<StatsStore>) {
    let scratch = ScratchDir::new(prefix);
    let path = scratch.join("stats.sqlite").to_string_lossy().into_owned();
    let store = StatsStore::new(&path).expect("stats store builds on a file path");
    store.open().expect("stats store opens");
    (scratch, path, Arc::new(store))
}

/// Drop `table` through a second connection, so the store's next read of it fails.
fn drop_table(path: &str, table: &str) {
    let conn = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization refused for the stats store file")
        .expect("open the stats store file");
    conn.execute_batch(&format!("DROP TABLE {table}"))
        .unwrap_or_else(|e| panic!("drop {table}: {e}"));
}

/// A reporter that records every message, and the list it records into.
fn collecting_reporter() -> (StatsStoreReadFailureReport, Arc<Mutex<Vec<String>>>) {
    let reports: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&reports);
    let report: StatsStoreReadFailureReport = Arc::new(move |message: &str| {
        sink.lock().unwrap().push(message.to_string());
    });
    (report, reports)
}

/// The one report, which must carry the read's error text ("no such table").
fn assert_one_report_naming_the_error(reports: &Arc<Mutex<Vec<String>>>, table: &str) {
    let reports = reports.lock().unwrap();
    assert_eq!(reports.len(), 1, "exactly one report per failed read, got {reports:?}");
    assert!(
        reports[0].contains("no such table") && reports[0].contains(table),
        "the report carries the read's error text, got {:?}",
        reports[0]
    );
}

// K-773: no Swift twin. Swift grounds the vector inside each failure test with `requireThrows`.
#[test]
fn read_failure_vector_fails_with_no_such_table() {
    // Grounds the vector: the store's own reads fail, with the text the reports must carry.
    let (_scratch, path, store) = opened_store("read-failure-vector");
    drop_table(&path, "topology_snapshots");
    drop_table(&path, "control");

    let fingerprint = store.load_topology_fingerprint(ESTATE_KEY).expect_err("fingerprint read fails");
    let snapshot = store.latest_topology_snapshot(Some(ESTATE_KEY)).expect_err("snapshot read fails");
    let flag = store.is_monitoring_enabled().expect_err("flag read fails");
    for (error, table) in [(fingerprint, "topology_snapshots"), (snapshot, "topology_snapshots"), (flag, "control")] {
        let text = format!("{error} {error:?}");
        assert!(text.contains("no such table") && text.contains(table), "got {text}");
    }
}

#[test]
fn fingerprint_loader_reports_a_failed_read_once_and_returns_nil() {
    let (_scratch, path, store) = opened_store("read-failure-fingerprint");
    let (report, reports) = collecting_reporter();
    let sink = StatsStoreTopologySink::with_reporter(store, report);
    drop_table(&path, "topology_snapshots");

    assert_eq!(sink.load_topology_fingerprint(ESTATE_KEY), None);
    assert_one_report_naming_the_error(&reports, "topology_snapshots");
}

#[test]
fn snapshot_loader_reports_a_failed_read_once_and_returns_nil() {
    let (_scratch, path, store) = opened_store("read-failure-snapshot");
    let (report, reports) = collecting_reporter();
    let sink = StatsStoreTopologySink::with_reporter(store, report);
    drop_table(&path, "topology_snapshots");

    assert_eq!(sink.load_topology_snapshot(ESTATE_KEY), None);
    assert_one_report_naming_the_error(&reports, "topology_snapshots");
}

#[test]
fn topology_gate_reports_a_failed_read_once_and_fails_open() {
    let (_scratch, path, store) = opened_store("read-failure-gate");
    let (report, reports) = collecting_reporter();
    let sink = StatsStoreTopologySink::with_reporter(Arc::clone(&store), report);
    // Off before the drop, so `true` below can only be the fail-open fallback.
    store.set_monitoring_enabled(false).expect("turn monitoring off");
    drop_table(&path, "control");

    assert!(sink.is_monitoring_enabled(), "a failed gate read fails open");
    assert_one_report_naming_the_error(&reports, "control");
}

#[test]
fn fingerprint_loader_returns_the_fingerprint_and_reports_nothing() {
    let (_scratch, _path, store) = opened_store("read-success-fingerprint");
    let (report, reports) = collecting_reporter();
    let sink = StatsStoreTopologySink::with_reporter(Arc::clone(&store), report);
    store
        .write_topology_snapshot(ESTATE_KEY, 1_735_689_600.0, r#"{"nodes":[]}"#, Some("fp-1"))
        .expect("write a snapshot");

    assert_eq!(sink.load_topology_fingerprint(ESTATE_KEY).as_deref(), Some("fp-1"));
    assert!(reports.lock().unwrap().is_empty(), "a successful read reports nothing");
}

#[test]
fn snapshot_loader_returns_the_snapshot_and_reports_nothing() {
    let (_scratch, _path, store) = opened_store("read-success-snapshot");
    let (report, reports) = collecting_reporter();
    let sink = StatsStoreTopologySink::with_reporter(Arc::clone(&store), report);
    store
        .write_topology_snapshot(ESTATE_KEY, 1_735_689_600.0, r#"{"nodes":[]}"#, Some("fp-1"))
        .expect("write a snapshot");

    assert_eq!(sink.load_topology_snapshot(ESTATE_KEY).as_deref(), Some(r#"{"nodes":[]}"#));
    assert!(reports.lock().unwrap().is_empty(), "a successful read reports nothing");
}

#[test]
fn topology_gate_reads_the_live_flag_and_reports_nothing() {
    let (_scratch, _path, store) = opened_store("read-success-gate");
    let (report, reports) = collecting_reporter();
    let sink = StatsStoreTopologySink::with_reporter(Arc::clone(&store), report);
    store.set_monitoring_enabled(false).expect("turn monitoring off");

    assert!(!sink.is_monitoring_enabled(), "a readable gate returns the stored flag");
    assert!(reports.lock().unwrap().is_empty(), "a successful read reports nothing");
}

// K-773: no Swift twin. Swift's StatsStore read failure tests always inject the reporter; none
// builds a loader or gate on the `EstateHost.stderrReadFailureReport` default.
#[test]
fn topology_sink_new_keeps_the_fallbacks() {
    // `new` reports to stderr, which a test cannot read; this pins only that the
    // default constructor keeps its signature and its fallbacks.
    let (_scratch, path, store) = opened_store("read-failure-sink-new");
    let sink = StatsStoreTopologySink::new(store);
    drop_table(&path, "topology_snapshots");
    drop_table(&path, "control");

    assert_eq!(sink.load_topology_fingerprint(ESTATE_KEY), None);
    assert_eq!(sink.load_topology_snapshot(ESTATE_KEY), None);
    assert!(sink.is_monitoring_enabled());
}

#[test]
fn monitoring_read_reports_a_failed_read_once_and_returns_nil() {
    let (_scratch, path, store) = opened_store("read-failure-monitoring");
    let (report, reports) = collecting_reporter();
    let control = StatsStoreMonitoringControl::with_reporter(store, report);
    drop_table(&path, "control");

    assert_eq!(control.read(), None, "a failed read is unavailable, never false");
    assert_one_report_naming_the_error(&reports, "control");
}

#[test]
fn monitoring_read_returns_the_flag_and_reports_nothing() {
    let (_scratch, _path, store) = opened_store("read-success-monitoring");
    let (report, reports) = collecting_reporter();
    let control = StatsStoreMonitoringControl::with_reporter(Arc::clone(&store), report);

    // A fresh store seeds monitoring "1".
    assert_eq!(control.read(), Some(true));
    store.set_monitoring_enabled(false).expect("turn monitoring off");
    assert_eq!(control.read(), Some(false));
    assert!(reports.lock().unwrap().is_empty(), "a successful read reports nothing");
}

// K-773: no Swift twin. Swift's tests always inject the reporter; none builds
// `StatsStoreMonitoringControl` on the `EstateHost.stderrReadFailureReport` default.
#[test]
fn monitoring_control_new_keeps_the_fallback() {
    // `new` reports to stderr; this pins the constructor and the `None` fallback.
    let (_scratch, path, store) = opened_store("read-failure-monitoring-new");
    let control = StatsStoreMonitoringControl::new(store);
    assert_eq!(control.read(), Some(true));
    drop_table(&path, "control");
    assert_eq!(control.read(), None);
}
