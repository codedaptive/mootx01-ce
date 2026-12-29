// conformance.rs
//
// Conformance tests for the ObserverSink Rust port.
//
// Sections (1, the schema-version pin, is the unit test in tests/conformance_unit.rs):
//   2. Control rows seeded on open — monitoring defaults ON; an operator-set
//      "off" survives a re-open; explicit writes of either value record user source.
//   3. Monitoring flag write-read round-trip.
//   4. Metric emit path via StatsSink → stored → readback matches.
//   5. Event emit path via StatsSink → stored → readback matches.
//   6. Monitoring off — sink discards samples.
//   7. Retention: deleteMetricsBefore rolls off old rows and clamp-ceiling rows
//      (ts at 9999-12-31T23:59:59Z), keeps new.
//   8. Retention: deleteEventsBefore rolls off old and clamp-ceiling event rows,
//      keeps new.
//   9. Tags JSON round-trip.
//  10. Empty tags round-trip.
//  11. An operator-set monitoring value survives closing and re-opening the store
//       (seed-if-absent must not overwrite it).
//  12. storageStats reports the SQLite-backed store's own DB-layer health.
//  13–18. Topology snapshot write/read, fingerprint persistence (round-trip, null
//       when omitted, updated by a later write), latest-wins upsert, per-estate
//       isolation, missing estate, None-estate newest with bytewise estate tie-break,
//       and None estate on an empty store.
//  (unnumbered) Metric aggregates by dropbox, latest metrics by names and
//       dropboxes, name-IN filtering (multiple names, empty input, dropbox filter,
//       and limit clamp), and metric row count.
//  22. Tag JSON bytes (SPEC §4.1): the stored `tags` TEXT is byte-exact for the
//      golden vectors V1–V6, and the old Swift escaped-slash form (D1) decodes to the
//      same map.
//
// The emit-path readbacks and the retention survivor checks allow 1 second of slack
// for millisecond encoding; the latest-metric and limit-clamp tests compare ts_epoch
// within 1e-6; other timestamp checks are exact.

use observer_sink::{PersistenceStatsSink, StatsStore, MetricRow};
use intellectus_lib::{EventKind, Intellectus, StatSample};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

// ─────────────────────────────────────────────────────────────────────────────
// Serialization of the three Intellectus-global tests in this file.
//
// Intellectus holds a process-wide installed sink and enabled flag. Tests 4, 5
// and 6 can race when scheduled concurrently, so each holds this mutex across
// its install → report → query → disable cycle. The mutex serializes only
// tests that acquire it.
// ─────────────────────────────────────────────────────────────────────────────
static INTELLECTUS_TEST_LOCK: std::sync::LazyLock<Mutex<()>> =
    std::sync::LazyLock::new(|| Mutex::new(()));

/// Create a temporary SQLite path for each test (unique per-test UUID in the name).
fn make_temp_path() -> String {
    let id = uuid::Uuid::new_v4();
    std::env::temp_dir()
        .join(format!("observer-sink-test-{id}.sqlite"))
        .to_string_lossy()
        .to_string()
}

/// Open a fresh StatsStore at a temporary path.
fn make_store() -> Arc<StatsStore> {
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("StatsStore::open");
    Arc::new(store)
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. Control rows seeded on open — monitoring defaults ON
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn monitoring_defaults_on_for_new_store() {
    let store = make_store();
    let monitoring_on = store.is_monitoring_enabled().expect("is_monitoring_enabled");
    // Monitoring defaults to ON for new estates.
    assert!(monitoring_on, "Expected monitoring ON by default for a new store");
}

#[test]
fn operator_monitoring_off_survives_reopen() {
    let path = make_temp_path();
    let store1 = StatsStore::new(&path).expect("StatsStore::new");
    store1.open().expect("open");

    // Fresh estate: monitoring defaults ON, source=default.
    assert!(store1.is_monitoring_enabled().expect("is_monitoring_enabled"));

    // Operator explicitly turns monitoring off → source becomes "user".
    store1.set_monitoring_enabled(false).expect("set false");
    assert!(!store1.is_monitoring_enabled().expect("is_monitoring_enabled"));
    store1.close().expect("close");

    let store2 = StatsStore::new(&path).expect("StatsStore::new");
    store2.open().expect("open");
    assert!(
        !store2.is_monitoring_enabled().expect("is_monitoring_enabled"),
        "Operator-set monitoring off must survive a store re-open"
    );
    store2.close().expect("close");
}

#[test]
fn set_monitoring_enabled_records_user_source() {
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("open");

    assert_eq!(read_monitoring_source(&path).as_deref(), Some("default"));

    store.set_monitoring_enabled(false).expect("set false");
    assert!(!store.is_monitoring_enabled().expect("is_monitoring_enabled"));
    assert_eq!(read_monitoring_source(&path).as_deref(), Some("user"));

    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("open");

    assert_eq!(read_monitoring_source(&path).as_deref(), Some("default"));
    store.set_monitoring_enabled(true).expect("set true");
    assert!(store.is_monitoring_enabled().expect("is_monitoring_enabled"));
    assert_eq!(read_monitoring_source(&path).as_deref(), Some("user"));
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. Monitoring flag round-trip
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn monitoring_flag_round_trip() {
    let store = make_store();

    // Default is ON.
    assert!(store.is_monitoring_enabled().unwrap(), "Expected monitoring ON by default");

    // Disable.
    store.set_monitoring_enabled(false).unwrap();
    assert!(!store.is_monitoring_enabled().unwrap());

    // Re-enable.
    store.set_monitoring_enabled(true).unwrap();
    assert!(store.is_monitoring_enabled().unwrap());
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. Metric emit path via StatsSink
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn metric_emit_readback() {
    // Serialize Intellectus-global tests — see INTELLECTUS_TEST_LOCK above.
    let _lock = INTELLECTUS_TEST_LOCK.lock().unwrap();

    let store = make_store();
    store.set_monitoring_enabled(true).unwrap();

    let dropbox_id = "rust-test-dropbox-metric";
    let sink = Arc::new(PersistenceStatsSink::new(Arc::clone(&store), dropbox_id.to_string()));
    Intellectus::install(sink);
    Intellectus::set_enabled(true);

    let ts: f64 = 1_700_000_000.0;
    let mut tags = std::collections::HashMap::new();
    tags.insert("kit".to_string(), "TestKit".to_string());
    tags.insert("op".to_string(), "capture".to_string());

    Intellectus::report_sample(StatSample::metric(
        "locus.capture.latency_ms".to_string(),
        42.0,
        tags,
        ts,
    ));

    // Rust sink is synchronous — no need to sleep; the insert happened inline.
    let rows = store.query_metrics(Some(dropbox_id)).unwrap();
    assert_eq!(rows.len(), 1, "Expected exactly one metric row");

    let row = rows.into_iter().next().unwrap();
    assert_eq!(row.name, "locus.capture.latency_ms");
    assert_eq!(row.value, 42.0);
    assert_eq!(row.tags.get("kit").map(|s| s.as_str()), Some("TestKit"));
    assert_eq!(row.tags.get("op").map(|s| s.as_str()), Some("capture"));
    assert_eq!(row.dropbox_id, dropbox_id);
    // ts is stored as ISO-8601 TEXT, read back as a millisecond Timestamp, and exposed
    // as f64 epoch seconds in row.ts_epoch.
    // Allow 1-second tolerance for millisecond rounding.
    assert!((row.ts_epoch - ts).abs() < 1.0, "ts mismatch: {} vs {}", row.ts_epoch, ts);

    Intellectus::set_enabled(false);
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. Event emit path via StatsSink
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn event_emit_readback() {
    // Serialize Intellectus-global tests — see INTELLECTUS_TEST_LOCK above.
    let _lock = INTELLECTUS_TEST_LOCK.lock().unwrap();

    let store = make_store();
    store.set_monitoring_enabled(true).unwrap();

    let dropbox_id = "rust-test-dropbox-event";
    let sink = Arc::new(PersistenceStatsSink::new(Arc::clone(&store), dropbox_id.to_string()));
    Intellectus::install(sink);
    Intellectus::set_enabled(true);

    let ts: f64 = 1_700_000_001.0;
    let row_uuid = uuid::Uuid::new_v4().to_string();
    let estate_id = "estate-abc-123";

    Intellectus::report_sample(StatSample::event(
        EventKind::Think,
        7,
        row_uuid.clone(),
        estate_id.to_string(),
        ts,
    ));

    let rows = store.query_events(Some(dropbox_id)).unwrap();
    assert_eq!(rows.len(), 1, "Expected exactly one event row");

    let row = rows.into_iter().next().unwrap();
    assert_eq!(row.kind, "think");
    assert_eq!(row.noun_type, 7);
    assert_eq!(row.estate_row_id, row_uuid);
    assert_eq!(row.estate, estate_id);
    assert_eq!(row.dropbox_id, dropbox_id);
    assert!((row.ts_epoch - ts).abs() < 1.0, "ts mismatch: {} vs {}", row.ts_epoch, ts);

    Intellectus::set_enabled(false);
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. Monitoring off — sink discards samples
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn sink_discards_when_monitoring_off() {
    // Serialize Intellectus-global tests — see INTELLECTUS_TEST_LOCK above.
    let _lock = INTELLECTUS_TEST_LOCK.lock().unwrap();

    let store = make_store();
    // Monitoring defaults ON; disable it explicitly to exercise the discard path.
    store.set_monitoring_enabled(false).expect("set_monitoring_enabled(false)");

    let dropbox_id = "rust-test-dropbox-off";
    let sink = Arc::new(PersistenceStatsSink::new(Arc::clone(&store), dropbox_id.to_string()));
    Intellectus::install(sink);
    Intellectus::set_enabled(true);

    Intellectus::report_sample(StatSample::metric(
        "should.not.land".to_string(),
        99.0,
        Default::default(),
        1_000_000.0,
    ));

    let rows = store.query_metrics(Some(dropbox_id)).unwrap();
    assert!(rows.is_empty(), "Expected no rows when monitoring is off");

    Intellectus::set_enabled(false);
}

// ─────────────────────────────────────────────────────────────────────────────
// 7. Retention: deleteMetricsBefore
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn retention_metrics() {
    let store = make_store();
    let dropbox_id = "rust-test-retention-metrics";

    let cutoff_secs = 1000.0_f64;
    let now_secs = 2000.0_f64;

    // Two old rows (ts < cutoff).
    store.insert_metric("old.metric", 1.0, &BTreeMap::new(), 500.0, dropbox_id).unwrap();
    store.insert_metric("old.metric", 2.0, &BTreeMap::new(), 999.0, dropbox_id).unwrap();

    // Two new rows (ts >= cutoff).
    store.insert_metric("new.metric", 3.0, &BTreeMap::new(), 1000.0, dropbox_id).unwrap();
    store.insert_metric("new.metric", 4.0, &BTreeMap::new(), 1500.0, dropbox_id).unwrap();

    let before_count = store.query_metrics(Some(dropbox_id)).unwrap().len();
    assert_eq!(before_count, 4);

    let deleted = store.delete_metrics_before(cutoff_secs, now_secs).unwrap();
    assert_eq!(deleted, 2, "Expected 2 old rows deleted");

    let after_rows = store.query_metrics(Some(dropbox_id)).unwrap();
    assert_eq!(after_rows.len(), 2, "Expected 2 new rows kept");

    for row in &after_rows {
        assert!(
            row.ts_epoch >= cutoff_secs - 1.0,
            "Survived row ts {} should be >= cutoff {}", row.ts_epoch, cutoff_secs
        );
        assert_eq!(row.name, "new.metric");
    }
}

/// Retention also removes rows whose stored `ts` sits at the clamp ceiling.
///
/// `epoch_to_iso8601` clamps whole seconds to 253_402_300_799, which is
/// 9999-12-31T23:59:59Z. An out-of-range epoch (for example milliseconds stamped
/// as seconds) therefore stores a TEXT `ts` at the ceiling. That TEXT sorts above
/// every real cutoff, so the plain `ts < cutoff` predicate never selects it. The
/// delete must also match the ceiling rows explicitly.
///
/// Vectors, identical for metrics and events (cutoff 2000.0):
///   1_700_000_000_000.0  ms stamped as seconds -> ceiling           REMOVED
///   1_700_000_000_000.5  fractional out-of-range -> ceiling .500Z   REMOVED
///   253_402_300_799.0    exactly the ceiling second                 REMOVED
///   253_402_300_798.0    one second below the ceiling (23:59:58Z)   KEPT
///   1000.0               old                                        REMOVED
///   3000.0               new                                        KEPT
#[test]
fn retention_removes_ceiling_metrics() {
    let store = make_store();
    let dropbox_id = "rust-test-retention-ceiling-metrics";
    let cutoff_secs = 2000.0_f64;
    let now_secs = 2500.0_f64;

    store.insert_metric("ceiling.ms_as_seconds", 1.0, &BTreeMap::new(), 1_700_000_000_000.0, dropbox_id).unwrap();
    store.insert_metric("ceiling.fractional", 2.0, &BTreeMap::new(), 1_700_000_000_000.5, dropbox_id).unwrap();
    store.insert_metric("ceiling.exact", 3.0, &BTreeMap::new(), 253_402_300_799.0, dropbox_id).unwrap();
    store.insert_metric("below.ceiling", 4.0, &BTreeMap::new(), 253_402_300_798.0, dropbox_id).unwrap();
    store.insert_metric("old", 5.0, &BTreeMap::new(), 1000.0, dropbox_id).unwrap();
    store.insert_metric("new", 6.0, &BTreeMap::new(), 3000.0, dropbox_id).unwrap();

    // Precondition: all six rows are stored and readable. The query drops any row
    // that fails to decode without an error, so this count guards the survivor check.
    let before = store.query_metrics(Some(dropbox_id)).expect("query before delete");
    assert_eq!(before.len(), 6, "precondition: all six vectors must be stored and readable");

    let deleted = store
        .delete_metrics_before(cutoff_secs, now_secs)
        .expect("delete_metrics_before must succeed");
    assert_eq!(
        deleted, 4,
        "the old row and the three ceiling rows must be deleted; the 798 and 3000 rows must stay"
    );

    let mut survivors: Vec<String> = store
        .query_metrics(Some(dropbox_id))
        .expect("query after delete")
        .into_iter()
        .map(|row| row.name)
        .collect();
    survivors.sort();
    assert_eq!(
        survivors,
        vec!["below.ceiling".to_string(), "new".to_string()],
        "surviving metric rows must be exactly the 798 row and the 3000 row"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 8. Retention: deleteEventsBefore
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn retention_events() {
    let store = make_store();
    let dropbox_id = "rust-test-retention-events";
    let cutoff_secs = 1000.0_f64;
    let now_secs = 2000.0_f64;

    let uuid1 = uuid::Uuid::new_v4().to_string();
    let uuid2 = uuid::Uuid::new_v4().to_string();
    let uuid3 = uuid::Uuid::new_v4().to_string();
    let uuid4 = uuid::Uuid::new_v4().to_string();

    store.insert_event("capture", 1, &uuid1, "e1", 500.0, dropbox_id).unwrap();
    store.insert_event("think", 2, &uuid2, "e1", 999.0, dropbox_id).unwrap();
    store.insert_event("capture", 3, &uuid3, "e1", 1000.0, dropbox_id).unwrap();
    store.insert_event("think", 4, &uuid4, "e1", 1500.0, dropbox_id).unwrap();

    let deleted = store.delete_events_before(cutoff_secs, now_secs).unwrap();
    assert_eq!(deleted, 2);

    let after_rows = store.query_events(Some(dropbox_id)).unwrap();
    assert_eq!(after_rows.len(), 2);

    for row in &after_rows {
        assert!(row.ts_epoch >= cutoff_secs - 1.0);
    }
}

/// Event twin of `retention_removes_ceiling_metrics`: the same six vectors and the
/// same expected survivors, checked against `event_samples`.
///
/// The store keeps `kind` as free TEXT with no CHECK constraint, so each vector
/// carries a distinct kind label that identifies the row on read-back.
#[test]
fn retention_removes_ceiling_events() {
    let store = make_store();
    let dropbox_id = "rust-test-retention-ceiling-events";
    let cutoff_secs = 2000.0_f64;
    let now_secs = 2500.0_f64;

    store.insert_event("ceiling.ms_as_seconds", 1, &uuid::Uuid::new_v4().to_string(), "e1", 1_700_000_000_000.0, dropbox_id).unwrap();
    store.insert_event("ceiling.fractional", 2, &uuid::Uuid::new_v4().to_string(), "e1", 1_700_000_000_000.5, dropbox_id).unwrap();
    store.insert_event("ceiling.exact", 3, &uuid::Uuid::new_v4().to_string(), "e1", 253_402_300_799.0, dropbox_id).unwrap();
    store.insert_event("below.ceiling", 4, &uuid::Uuid::new_v4().to_string(), "e1", 253_402_300_798.0, dropbox_id).unwrap();
    store.insert_event("old", 5, &uuid::Uuid::new_v4().to_string(), "e1", 1000.0, dropbox_id).unwrap();
    store.insert_event("new", 6, &uuid::Uuid::new_v4().to_string(), "e1", 3000.0, dropbox_id).unwrap();

    // Precondition: all six rows are stored and readable (see the metrics twin).
    let before = store.query_events(Some(dropbox_id)).expect("query before delete");
    assert_eq!(before.len(), 6, "precondition: all six vectors must be stored and readable");

    let deleted = store
        .delete_events_before(cutoff_secs, now_secs)
        .expect("delete_events_before must succeed");
    assert_eq!(
        deleted, 4,
        "the old row and the three ceiling rows must be deleted; the 798 and 3000 rows must stay"
    );

    let mut survivors: Vec<String> = store
        .query_events(Some(dropbox_id))
        .expect("query after delete")
        .into_iter()
        .map(|row| row.kind)
        .collect();
    survivors.sort();
    assert_eq!(
        survivors,
        vec!["below.ceiling".to_string(), "new".to_string()],
        "surviving event rows must be exactly the 798 row and the 3000 row"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 9. Tags JSON round-trip
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn tags_json_round_trip() {
    let store = make_store();
    let dropbox_id = "rust-test-tags";

    let mut tags = BTreeMap::new();
    tags.insert("alpha".to_string(), "one".to_string());
    tags.insert("beta".to_string(), "two".to_string());
    tags.insert("gamma".to_string(), "three".to_string());

    store.insert_metric("tags.test", 0.0, &tags, 1_000_000.0, dropbox_id).unwrap();

    let rows = store.query_metrics(Some(dropbox_id)).unwrap();
    let row = rows.into_iter().next().expect("Expected a row");
    assert_eq!(row.tags.get("alpha").map(|s| s.as_str()), Some("one"));
    assert_eq!(row.tags.get("beta").map(|s| s.as_str()), Some("two"));
    assert_eq!(row.tags.get("gamma").map(|s| s.as_str()), Some("three"));
    assert_eq!(row.tags.len(), 3);
}

// ─────────────────────────────────────────────────────────────────────────────
// 10. Empty tags
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn empty_tags_round_trip() {
    let store = make_store();
    let dropbox_id = "rust-test-emptytags";

    store.insert_metric("no.tags", 5.0, &BTreeMap::new(), 1_000_000.0, dropbox_id).unwrap();

    let rows = store.query_metrics(Some(dropbox_id)).unwrap();
    let row = rows.into_iter().next().expect("Expected a row");
    assert!(row.tags.is_empty());
}

// ─────────────────────────────────────────────────────────────────────────────
// 11. Monitoring flag survives store close + reopen (seed-if-absent)
//
// The first open installs the default ("1") and every later open is a no-op for
// that row, so an operator-set value survives a close + reopen cycle.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn monitoring_flag_survives_reopen() {
    // Use a named temp file so we can reopen the same path.
    let path = make_temp_path();

    // First open: install defaults.
    {
        let store = StatsStore::new(&path).expect("StatsStore::new (first open)");
        store.open().expect("open (first open)");

        // Default is ON.
        assert!(store.is_monitoring_enabled().unwrap(), "Default must be ON for a new store");

        store.set_monitoring_enabled(false).unwrap();
        assert!(!store.is_monitoring_enabled().unwrap(), "Must be off after set");

        // Close — simulates process restart boundary.
        store.close().expect("close");
    }

    {
        let store = StatsStore::new(&path).expect("StatsStore::new (reopen)");
        store.open().expect("open (reopen)");

        assert!(
            !store.is_monitoring_enabled().unwrap(),
            "Operator-set monitoring=off must survive a close/reopen cycle"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 12. storageStats reports the SQLite-backed store's own DB-layer health
//
// Verifies:
//   - storage_stats() returns Some(StorageStats) for the SQLite backend.
//   - The snapshot is stamped with the caller-supplied now_secs (determinism).
//   - SQLite-specific fields (page_size, page_count, freelist_page_count,
//     wal_frame_count) are Some (SQLite backend always populates them).
//   - logical_size_bytes > 0 (the freshly-opened store has at least the
//     header page).
//   - PostgreSQL-only and InMemory-only fields are None for SQLite.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn storage_stats_reports_backend_health() {
    let store = make_store();

    // Insert a metric so the DB is non-trivially populated.
    store
        .insert_metric("stats.test", 1.0, &BTreeMap::new(), 1_700_000_000.0, "stats-test-dropbox")
        .unwrap();

    // Caller-supplied timestamp (determinism: no SystemTime::now() inside engine).
    let now_secs: i64 = 1_700_000_100;
    let stats_opt = store.storage_stats(now_secs).expect("storage_stats failed");

    let stats = stats_opt.expect("Expected Some(StorageStats) for SQLite backend");

    // The snapshot must be stamped with the caller-supplied now_secs.
    assert_eq!(
        stats.captured_at_secs, now_secs,
        "captured_at_secs must equal the caller-supplied now_secs (determinism)"
    );

    // logical_size_bytes > 0: even an empty SQLite database occupies at least
    // one page (the header page, always page_size bytes).
    assert!(
        stats.logical_size_bytes > 0,
        "logical_size_bytes must be > 0 for any opened SQLite database"
    );

    // SQLite-specific fields must be Some for the SQLite backend.
    assert!(
        stats.page_size.is_some(),
        "page_size must be Some for SQLite backend"
    );
    assert!(
        stats.page_count.is_some(),
        "page_count must be Some for SQLite backend"
    );
    assert!(
        stats.freelist_page_count.is_some(),
        "freelist_page_count must be Some for SQLite backend"
    );
    // wal_frame_count: Some(N) where N >= 0 for SQLite. The WAL file may not
    // exist yet (journal_mode=WAL auto-creates on first write); either way the
    // field is Some.
    assert!(
        stats.wal_frame_count.is_some(),
        "wal_frame_count must be Some for SQLite backend"
    );

    // PostgreSQL-only fields must be None for SQLite.
    assert!(
        stats.cache_hit_ratio.is_none(),
        "cache_hit_ratio must be None for SQLite backend"
    );
    assert!(
        stats.transaction_commit_count.is_none(),
        "transaction_commit_count must be None for SQLite backend"
    );
    assert!(
        stats.deadlock_count.is_none(),
        "deadlock_count must be None for SQLite backend"
    );

    // InMemory-only fields must be None for SQLite.
    assert!(
        stats.row_count.is_none(),
        "row_count must be None for SQLite backend"
    );
    assert!(
        stats.blob_count.is_none(),
        "blob_count must be None for SQLite backend"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 13–18. Topology snapshot write/read, fingerprint and None-estate queries.
// ─────────────────────────────────────────────────────────────────────────────

/// 13. write_topology_snapshot stores payload and latest_topology_snapshot returns it.
#[test]
fn topology_snapshot_round_trip() {
    let store = make_store();
    let estate = "estate-topology-001";
    let generated_at_secs = 1_700_000_000.0f64;
    let payload = r#"{"nodes":[],"edges":[],"communities":[],"structurePending":false,"generatedTs":"2023-11-14T22:13:20.000Z"}"#;

    store
        .write_topology_snapshot(estate, generated_at_secs, payload, None)
        .expect("write_topology_snapshot must succeed");

    let result = store
        .latest_topology_snapshot(Some(estate))
        .expect("latest_topology_snapshot must not error");
    let got = result.expect("Expected Some(payload) after write");
    assert_eq!(got, payload, "Stored payload must round-trip verbatim");
}

/// write_topology_snapshot persists the fingerprint; load_topology_fingerprint
/// returns it.
#[test]
fn topology_fingerprint_round_trip() {
    let store = make_store();
    let estate = "estate-topology-fp-001";
    let payload = r#"{"nodes":[],"structurePending":false}"#;
    let fingerprint = "3:1:0:0:0:42:7:18446744073709551615";

    // No fingerprint persisted yet → load returns None.
    let before = store
        .load_topology_fingerprint(estate)
        .expect("load_topology_fingerprint must not error");
    assert_eq!(before, None, "No fingerprint should exist before the first write");

    store
        .write_topology_snapshot(estate, 1_700_000_000.0, payload, Some(fingerprint))
        .expect("write must succeed");

    let after = store
        .load_topology_fingerprint(estate)
        .expect("load_topology_fingerprint must not error");
    assert_eq!(after.as_deref(), Some(fingerprint), "Persisted fingerprint must round-trip verbatim");
}

/// write_topology_snapshot without a fingerprint leaves the column null.
#[test]
fn topology_fingerprint_null_when_omitted() {
    let store = make_store();
    let estate = "estate-topology-fp-002";
    let payload = r#"{"structurePending":false}"#;

    store
        .write_topology_snapshot(estate, 1_700_000_000.0, payload, None)
        .expect("write must succeed");

    let fp = store
        .load_topology_fingerprint(estate)
        .expect("load_topology_fingerprint must not error");
    assert_eq!(fp, None, "Omitted fingerprint must read back as None (null column)");
}

/// A later write updates the persisted fingerprint.
#[test]
fn topology_fingerprint_latest_wins() {
    let store = make_store();
    let estate = "estate-topology-fp-003";
    let payload = r#"{"structurePending":false}"#;

    store
        .write_topology_snapshot(estate, 1_000_000.0, payload, Some("fp-old"))
        .expect("first write must succeed");
    store
        .write_topology_snapshot(estate, 2_000_000.0, payload, Some("fp-new"))
        .expect("second write must succeed");

    let fp = store
        .load_topology_fingerprint(estate)
        .expect("load_topology_fingerprint must not error");
    assert_eq!(fp.as_deref(), Some("fp-new"), "Latest write must supersede the previous fingerprint");
}

/// 14. write_topology_snapshot overwrites the previous snapshot for the same estate.
#[test]
fn topology_snapshot_latest_wins() {
    let store = make_store();
    let estate = "estate-topology-002";

    store
        .write_topology_snapshot(estate, 1_000_000.0, "first-payload", None)
        .expect("first write must succeed");
    store
        .write_topology_snapshot(estate, 2_000_000.0, "second-payload", None)
        .expect("second write must succeed");

    let result = store
        .latest_topology_snapshot(Some(estate))
        .expect("latest_topology_snapshot must not error");
    let got = result.expect("Expected Some after two writes");
    // Latest-wins: only second-payload survives.
    assert_eq!(got, "second-payload", "Second write must supersede the first");
}

/// 15. Topology snapshots for different estates are independent.
#[test]
fn topology_snapshot_per_estate_isolation() {
    let store = make_store();
    let estate_a = "estate-topology-A";
    let estate_b = "estate-topology-B";

    store
        .write_topology_snapshot(estate_a, 1_000_000.0, "payload-A", None)
        .expect("write estate A must succeed");
    store
        .write_topology_snapshot(estate_b, 1_000_000.0, "payload-B", None)
        .expect("write estate B must succeed");

    let got_a = store
        .latest_topology_snapshot(Some(estate_a))
        .expect("read estate A must not error")
        .expect("estate A must be Some");
    let got_b = store
        .latest_topology_snapshot(Some(estate_b))
        .expect("read estate B must not error")
        .expect("estate B must be Some");

    assert_eq!(got_a, "payload-A", "Estate A payload must be isolated");
    assert_eq!(got_b, "payload-B", "Estate B payload must be isolated");
}

/// 16. latest_topology_snapshot returns None for unknown estate.
#[test]
fn topology_snapshot_missing_returns_none() {
    let store = make_store();
    let result = store
        .latest_topology_snapshot(Some("no-such-estate"))
        .expect("query must not error");
    assert!(result.is_none(), "Unknown estate must return None");
}

/// 17. None estate returns the newest snapshot across all estates — the
/// moot-mgr dashboard's default ("all") view reads without an estate key.
#[test]
fn topology_snapshot_none_estate_returns_newest() {
    let store = make_store();
    store
        .write_topology_snapshot("estate-older", 1_000_000.0, "payload-older", None)
        .expect("write older must succeed");
    store
        .write_topology_snapshot("estate-newer", 2_000_000.0, "payload-newer", None)
        .expect("write newer must succeed");

    let got = store
        .latest_topology_snapshot(None)
        .expect("query must not error")
        .expect("must be Some");
    assert_eq!(got, "payload-newer",
               "None estate must return the newest generated_at across estates");
}

/// 17b. Newest wins regardless of write order. The newer row is written first here,
/// so a tie-break by iteration order would wrongly return the older row.
#[test]
fn topology_snapshot_none_newest_wins_regardless_of_order() {
    let store = make_store();
    store
        .write_topology_snapshot("estate-newer", 2_000_000.0, "payload-newer", None)
        .expect("write newer must succeed");
    store
        .write_topology_snapshot("estate-older", 1_000_000.0, "payload-older", None)
        .expect("write older must succeed");

    let got = store
        .latest_topology_snapshot(None)
        .expect("query must not error")
        .expect("must be Some");
    assert_eq!(
        got, "payload-newer",
        "newest generated_at must win even when the newer row is written/iterated first"
    );
}

// Equal timestamps choose the bytewise-smallest estate, even when written first.
#[test]
fn topology_snapshot_nil_estate_tie_smallest_estate_written_first() {
    let store = make_store();
    store
        .write_topology_snapshot("estate-a", 1_500_000.0, "payload-a", None)
        .expect("write estate-a must succeed");
    store
        .write_topology_snapshot("estate-b", 1_500_000.0, "payload-b", None)
        .expect("write estate-b must succeed");

    let got = store
        .latest_topology_snapshot(None)
        .expect("query must not error");
    assert_eq!(
        got.as_deref(), Some("payload-a"),
        "equal generated_at must select the bytewise-smallest estate, even when written first"
    );
}

// Equal timestamps choose the bytewise-smallest estate, even when written last.
#[test]
fn topology_snapshot_nil_estate_tie_smallest_estate_written_last() {
    let store = make_store();
    store
        .write_topology_snapshot("estate-b", 1_500_000.0, "payload-b", None)
        .expect("write estate-b must succeed");
    store
        .write_topology_snapshot("estate-a", 1_500_000.0, "payload-a", None)
        .expect("write estate-a must succeed");

    let got = store
        .latest_topology_snapshot(None)
        .expect("query must not error");
    assert_eq!(
        got.as_deref(), Some("payload-a"),
        "equal generated_at must select the bytewise-smallest estate, even when written last"
    );
}

// Canonically equivalent estates tie-break by UTF-8 bytes, not normalized text.
#[test]
fn topology_snapshot_nil_estate_tie_orders_estates_by_utf8_bytes() {
    let store = make_store();
    let nfc = "\u{e9}";
    let nfd = "e\u{301}";
    assert_ne!(nfc.as_bytes(), nfd.as_bytes(), "the estate spellings must have distinct UTF-8 bytes for the bytewise tie rule");
    store
        .write_topology_snapshot(nfc, 1_500_000.0, "payload-nfc", None)
        .expect("write NFC estate must succeed");
    store
        .write_topology_snapshot(nfd, 1_500_000.0, "payload-nfd", None)
        .expect("write NFD estate must succeed");

    let got = store
        .latest_topology_snapshot(None)
        .expect("query must not error");
    assert_eq!(
        got.as_deref(), Some("payload-nfd"),
        "equal generated_at must select the estate with smaller UTF-8 bytes (0x65 before 0xC3)"
    );
}

/// 18. None estate returns None on an empty store.
#[test]
fn topology_snapshot_none_estate_empty_store() {
    let store = make_store();
    let result = store
        .latest_topology_snapshot(None)
        .expect("query must not error");
    assert!(result.is_none());
}

// ─────────────────────────────────────────────────────────────────────────────
// query_metric_aggregates_by_dropbox — aggregate query
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn metric_aggregates_by_dropbox_correctness() {
    let store = make_store();

    // Insert 3 rows for dropbox-A (ts=100s,200s,300s) and 2 rows for dropbox-B
    // (ts=50s,150s). dropbox-C receives no rows.
    let ts_a = [100.0_f64, 200.0, 300.0];
    let ts_b = [50.0_f64, 150.0];
    for &ts in &ts_a {
        store
            .insert_metric("m", 1.0, &BTreeMap::new(), ts, "dropbox-A")
            .expect("insert must succeed");
    }
    for &ts in &ts_b {
        store
            .insert_metric("m", 1.0, &BTreeMap::new(), ts, "dropbox-B")
            .expect("insert must succeed");
    }

    let aggs = store
        .query_metric_aggregates_by_dropbox(&["dropbox-A", "dropbox-B", "dropbox-C"])
        .expect("aggregate query must not error");

    assert_eq!(aggs.len(), 3, "must return one aggregate per requested ID");

    let a = aggs.iter().find(|x| x.dropbox_id == "dropbox-A").expect("A must be present");
    assert_eq!(a.metric_count, 3, "dropbox-A must have 3 rows");
    assert!(a.last_metric_ts.is_some(), "dropbox-A last_metric_ts must be Some");

    let b = aggs.iter().find(|x| x.dropbox_id == "dropbox-B").expect("B must be present");
    assert_eq!(b.metric_count, 2, "dropbox-B must have 2 rows");

    let c = aggs.iter().find(|x| x.dropbox_id == "dropbox-C").expect("C must be present");
    assert_eq!(c.metric_count, 0, "dropbox-C must have 0 rows (no inserts)");
    assert!(c.last_metric_ts.is_none(), "dropbox-C last_metric_ts must be None");

    // ISO-8601 strings are lexicographically sortable: A's newest (t=300) > B's newest (t=150).
    let a_ts = a.last_metric_ts.as_deref().unwrap();
    let b_ts = b.last_metric_ts.as_deref().unwrap();
    assert!(a_ts > b_ts, "A last_ts (t=300) must be newer than B last_ts (t=150); got A={a_ts}, B={b_ts}");
}

#[test]
fn metric_aggregates_empty_input_returns_empty() {
    let store = make_store();
    let aggs = store
        .query_metric_aggregates_by_dropbox(&[])
        .expect("empty input must succeed");
    assert!(aggs.is_empty(), "empty input must yield empty output");
}

// ─────────────────────────────────────────────────────────────────────────────
// query_latest_metrics_by_names_and_dropboxes — per-pair latest-row query
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn latest_metrics_by_names_and_dropboxes_group_count() {
    let store = make_store();

    // Seed 16 rows across 2 names × 2 dropboxes (4 rows per pair).
    // Timestamps are sequential (ts=1.0, 2.0, ..., 16.0).
    let names = ["metric.a", "metric.b"];
    let dropboxes = ["dropbox-1", "dropbox-2"];
    let mut ts = 1.0_f64;
    let rows_per_group = 4_usize;
    for name in &names {
        for dropbox in &dropboxes {
            for _ in 0..rows_per_group {
                store
                    .insert_metric(name, ts, &BTreeMap::new(), ts, dropbox)
                    .expect("insert must succeed");
                ts += 1.0;
            }
        }
    }

    let result = store
        .query_latest_metrics_by_names_and_dropboxes(&names, &dropboxes)
        .expect("query must succeed");

    // Must return exactly 4 rows (one per group); a per-row result holds 16 and fails.
    assert_eq!(
        result.len(),
        names.len() * dropboxes.len(),
        "must return one row per (name, dropboxID) pair; got {}",
        result.len()
    );

    // Verify each row is the LATEST (highest ts) for its group.
    for name in &names {
        for dropbox in &dropboxes {
            let row = result.iter().find(|r| r.name == *name && r.dropbox_id == *dropbox)
                .unwrap_or_else(|| panic!("row for ({name}, {dropbox}) must be present"));
            // The max ts for this group is the last row inserted for (name, dropbox).
            // Rows within one group share sequential timestamps; find the group's max.
            let all = store
                .query_metrics_by_names(&[name], Some(dropbox), None)
                .expect("group query must succeed");
            let max_ts = all.iter().map(|r| r.ts_epoch).fold(f64::NEG_INFINITY, f64::max);
            assert!(
                (row.ts_epoch - max_ts).abs() < 1e-6,
                "latest row for ({name}, {dropbox}) must have max ts_epoch {max_ts}; got {}",
                row.ts_epoch
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// query_metrics_by_names — name-IN filter
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn query_metrics_by_names_filters_correctly() {
    let store = make_store();
    let dropbox_id = "test-dropbox-bynames";
    store.insert_metric("a", 1.0, &BTreeMap::new(), 100.0, dropbox_id).expect("insert must succeed");
    store.insert_metric("b", 2.0, &BTreeMap::new(), 101.0, dropbox_id).expect("insert must succeed");
    store.insert_metric("c", 3.0, &BTreeMap::new(), 102.0, dropbox_id).expect("insert must succeed");

    let rows = store.query_metrics_by_names(&["a", "b"], None, None).expect("query must succeed");
    assert_eq!(rows.len(), 2, "Expected exactly 2 rows (a and b)");
    let names: BTreeSet<_> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, BTreeSet::from(["a", "b"]), "Expected only names 'a' and 'b'");
    assert!(!names.contains("c"), "Row 'c' must not appear in the result");
}

#[test]
fn query_metrics_by_names_clamps_oversized_limit() {
    // Store-level bound: an oversized supplied limit is clamped to
    // MAX_METRIC_ROWS_PER_NAMED_QUERY by the store itself, whatever the caller passes.
    let path = make_temp_path();
    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("StatsStore::open");
    let cap = StatsStore::MAX_METRIC_ROWS_PER_NAMED_QUERY;
    let total = cap + 8;

    // Seed cap + 8 rows through a raw connection in one transaction so the
    // clamp is observable without the cost of a commit per row. The name,
    // value, tags, timestamp and dropbox match insert_metric for each i; tags
    // are "{}" and timestamps are ISO-8601 UTC TEXT with milliseconds.
    // The row_id is a deterministic uppercase UUID unique per i rather than
    // the random UUID insert_metric generates. Drop the connection before querying.
    {
        let conn = open_gated(&path);
        conn.execute_batch(&format!(
            r#"BEGIN;
               INSERT INTO "metric_samples" ("row_id", "name", "value", "tags", "ts", "dropbox_id")
               WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < {last})
               SELECT printf('00000000-0000-4000-8000-%012X', i), 'clamp-metric', CAST(i AS REAL),
                      '{{}}', strftime('%Y-%m-%dT%H:%M:%fZ', i, 'unixepoch'), 'clamp-box'
               FROM n;
               COMMIT;"#,
            last = total - 1
        ))
        .expect("raw: clamp seed insert failed");
    }

    // Oversized limit → clamped to the cap; DESC keeps the NEWEST rows.
    let rows = store
        .query_metrics_by_names(&["clamp-metric"], None, Some(usize::MAX))
        .expect("clamped query must succeed");
    assert_eq!(rows.len(), cap, "oversized limit must be clamped to the cap");
    assert!(
        (rows[0].ts_epoch - (total - 1) as f64).abs() < 1e-6,
        "clamped result must keep the newest rows (DESC); got ts {}",
        rows[0].ts_epoch
    );

    // A normal small limit is unaffected by the clamp.
    let ten = store
        .query_metrics_by_names(&["clamp-metric"], None, Some(10))
        .expect("small-limit query must succeed");
    assert_eq!(ten.len(), 10, "a limit below the cap must be honoured exactly");
    assert!((ten[0].ts_epoch - (total - 1) as f64).abs() < 1e-6);
}

#[test]
fn query_metrics_by_names_empty_set_returns_empty() {
    let store = make_store();
    store.insert_metric("x", 1.0, &BTreeMap::new(), 100.0, "test-dropbox-bynames-empty")
        .expect("insert must succeed");

    let rows = store.query_metrics_by_names(&[], None, None).expect("query must succeed");
    assert!(rows.is_empty(), "Empty name set must return [] immediately");
}

#[test]
fn query_metrics_by_names_with_dropbox_filter() {
    let store = make_store();
    store.insert_metric("m", 1.0, &BTreeMap::new(), 100.0, "box-1").expect("insert must succeed");
    store.insert_metric("m", 2.0, &BTreeMap::new(), 101.0, "box-2").expect("insert must succeed");

    let rows = store.query_metrics_by_names(&["m"], Some("box-1"), None).expect("query must succeed");
    assert_eq!(rows.len(), 1, "Expected 1 row for box-1 only");
    assert_eq!(rows.first().map(|row| row.dropbox_id.as_str()), Some("box-1"));
}

// ─────────────────────────────────────────────────────────────────────────────
// count_metrics — COUNT(*) aggregate
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn count_metrics_returns_correct_count() {
    let store = make_store();
    assert_eq!(store.count_metrics().expect("count must succeed"), 0, "Empty store must report 0");

    let dropbox_id = "test-dropbox-count";
    store.insert_metric("m1", 1.0, &BTreeMap::new(), 100.0, dropbox_id).expect("insert must succeed");
    store.insert_metric("m2", 2.0, &BTreeMap::new(), 101.0, dropbox_id).expect("insert must succeed");
    store.insert_metric("m3", 3.0, &BTreeMap::new(), 102.0, dropbox_id).expect("insert must succeed");

    assert_eq!(store.count_metrics().expect("count must succeed"), 3, "Expected count 3 after three inserts");
}

#[test]
fn latest_metrics_by_names_and_dropboxes_empty_inputs() {
    let store = make_store();
    let empty_names: Vec<MetricRow> = store
        .query_latest_metrics_by_names_and_dropboxes(&[], &["dropbox-1"])
        .expect("empty names must succeed");
    assert!(empty_names.is_empty(), "empty names must yield empty result");

    let empty_dropboxes: Vec<MetricRow> = store
        .query_latest_metrics_by_names_and_dropboxes(&["metric.a"], &[])
        .expect("empty dropboxes must succeed");
    assert!(empty_dropboxes.is_empty(), "empty dropboxes must yield empty result");
}

/// Open a raw connection to `path` with the default flags, through EstateEncryption's
/// recorded-initialisation gate (R-261, via PersistenceKit's `sqlite_open_v2`, which returns a
/// refusal as `StorageError`). A refused SQLite
/// initialisation fails the test here instead of being masked by the raw open.
pub(crate) fn open_gated<P: AsRef<std::path::Path>>(path: P) -> rusqlite::Connection {
    persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("raw: SQLite initialisation was refused (R-261 recorded-initialisation gate)")
        .expect("raw: could not open DB")
}

/// The `schema_version` recorded for ObserverSink in `_storagekit_migrations`.
fn stored_schema_version(conn: &rusqlite::Connection) -> i64 {
    conn.query_row(
        r#"SELECT "version" FROM "_storagekit_migrations" WHERE "kit_id" = 'ObserverSink'"#,
        [],
        |row| row.get(0),
    )
    .expect("version query must succeed")
}

/// The names of the indexes on `metric_samples`, excluding the implicit
/// `sqlite_autoindex_*` indexes that back the primary key.
fn metric_samples_index_names(conn: &rusqlite::Connection) -> BTreeSet<String> {
    let mut stmt = conn
        .prepare(
            "SELECT name FROM sqlite_master \
             WHERE type = 'index' AND tbl_name = 'metric_samples' \
               AND name NOT GLOB 'sqlite_autoindex_*'",
        )
        .expect("sqlite_master index prepare must succeed");
    stmt.query_map([], |row| row.get::<_, String>(0))
        .expect("sqlite_master index query must succeed")
        .map(|r| r.expect("index name row must decode"))
        .collect()
}

/// The metric_samples index set at schema v6: the ts index, the composite
/// (dropbox_id, name, ts) index, and the name-only (name, ts) index that serves
/// name-only metric queries.
fn expected_v6_metric_indices() -> BTreeSet<String> {
    [
        "idx_metric_samples_ts",
        "idx_metric_samples_dropbox_name_ts",
        "idx_metric_samples_name_ts",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Read a raw `control` value by key, `None` when the row is absent.
fn read_control_row(path: &str, key: &str) -> Option<String> {
    use rusqlite::OptionalExtension;
    let conn = open_gated(path);
    conn.query_row(
        "SELECT value FROM control WHERE key = ?1",
        [key],
        |row| row.get(0),
    )
    .optional()
    .expect("control query must succeed")
}

/// Read the raw `monitoring_source` control value, `None` when the row is absent.
fn read_monitoring_source(path: &str) -> Option<String> {
    read_control_row(path, "monitoring_source")
}

// ─────────────────────────────────────────────────────────────────────────────
// 21. Name-only metric index (v5→v6 hop)
//
// query_metrics_by_names with no dropbox filter runs `WHERE name IN (...)
// ORDER BY ts`. The composite (dropbox_id, name, ts) index cannot serve it
// because dropbox_id leads, and the ts index forces a scan. The v6 schema adds
// idx_metric_samples_name_ts (name, ts) for that query shape.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn fresh_store_has_name_index_at_v7() {
    let path = make_temp_path();

    let store = StatsStore::new(&path).expect("StatsStore::new (fresh)");
    store.open().expect("open (fresh)");
    store.close().expect("close (fresh)");
    drop(store);

    let conn = open_gated(&path);

    let stored_version = stored_schema_version(&conn);
    assert_eq!(
        stored_version, 7,
        "a fresh store must record schema version 7; got {stored_version}"
    );

    assert_eq!(
        metric_samples_index_names(&conn),
        expected_v6_metric_indices(),
        "a fresh store must create the v6 metric_samples index set"
    );
    assert_eq!(read_control_row(&path, "monitoring").as_deref(), Some("1"));
    assert_eq!(
        read_control_row(&path, "monitoring_source").as_deref(),
        Some("default")
    );
}

#[test]
fn name_only_metric_query_uses_name_index() {
    let path = make_temp_path();

    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("open");

    // The same shape as the name-only query: IN on name, ordered by ts, limited.
    let conn = open_gated(&path);
    let mut stmt = conn
        .prepare(
            "EXPLAIN QUERY PLAN SELECT * FROM metric_samples \
             WHERE name IN ('a', 'b') ORDER BY ts DESC LIMIT 10",
        )
        .expect("EXPLAIN QUERY PLAN prepare must succeed");
    // EXPLAIN QUERY PLAN rows are (id, parent, notused, detail); the plan text is in detail.
    let details: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(3))
        .expect("EXPLAIN QUERY PLAN query must succeed")
        .map(|r| r.expect("plan row must decode"))
        .collect();
    assert!(
        details
            .iter()
            .any(|d| d.contains("idx_metric_samples_name_ts")),
        "name-only metric query must plan through idx_metric_samples_name_ts; plan: {details:?}"
    );
    drop(stmt);
    drop(conn);
    store.close().expect("close");
}

// ─────────────────────────────────────────────────────────────────────────────
// 22. Tag JSON bytes (SPEC §4.1)
//
// The stored `tags` TEXT is a byte-level contract: keys in bytewise UTF-8 order,
// `/` not escaped, no whitespace, and serde_json's escapes. Each vector inserts a
// map with insert_metric, reads the raw column, and compares its hex with the
// contract hex. The hex is authoritative; each vector's comment gives the readable
// form that the hex decodes to.
//
// The shared golden-byte contract (OBSERVERSINK_SPEC §4.1) is authoritative: the
// Swift and Rust encoders must both produce these bytes. A failure here means the
// Rust encoder changed, not the vectors.
// ─────────────────────────────────────────────────────────────────────────────

/// Deletes a temp store file and its WAL and SHM sidecars when dropped, so a
/// failing assertion does not leave them behind.
struct TempStoreFiles(String);

impl Drop for TempStoreFiles {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let _ = std::fs::remove_file(format!("{}-wal", self.0));
        let _ = std::fs::remove_file(format!("{}-shm", self.0));
    }
}

/// Build a tag map from literal pairs.
fn tag_map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Lowercase hex of `bytes`, the form the golden vectors are written in.
fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Insert one metric carrying `tags` and return the raw `tags` TEXT the store wrote.
/// The column is read through a raw connection, so the check sees the stored bytes,
/// not the decoded map.
fn stored_tags_text(tags: &BTreeMap<String, String>) -> String {
    let path = make_temp_path();
    let _files = TempStoreFiles(path.clone());
    let dropbox_id = "rust-test-d23-stored-tags";

    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("open");
    store
        .insert_metric("tags.bytes", 0.0, tags, 1_000_000.0, dropbox_id)
        .expect("insert_metric");
    store.close().expect("close");

    let conn = open_gated(&path);
    conn.query_row(
        "SELECT tags FROM metric_samples WHERE dropbox_id = ?1",
        [dropbox_id],
        |row| row.get::<_, String>(0),
    )
    .expect("exactly one metric row must be stored")
}

/// Assert that inserting `tags` stores exactly the bytes `expected_hex` describes.
fn assert_stored_tags_hex(tags: &BTreeMap<String, String>, expected_hex: &str) {
    let stored = stored_tags_text(tags);
    assert_eq!(
        hex_encode(stored.as_bytes()),
        expected_hex,
        "stored tags TEXT was {stored:?}"
    );
}

/// V1: the empty map stores `{}`.
#[test]
fn d23_tags_v1_empty_map_stores_braces() {
    assert_stored_tags_hex(&BTreeMap::new(), "7b7d");
}

/// V2: `/` is stored raw, not as `\/`.
/// Readable: {"path":"a/b/c","route":"/api/v1/"}
#[test]
fn d23_tags_v2_slash_is_not_escaped() {
    let tags = tag_map(&[("path", "a/b/c"), ("route", "/api/v1/")]);
    assert_stored_tags_hex(
        &tags,
        "7b2270617468223a22612f622f63222c22726f757465223a222f6170692f76312f227d",
    );
}

/// V3: keys sort bytewise, so uppercase precedes lowercase.
/// Readable: {"A":"4","B":"2","a":"3","b":"1"}
#[test]
fn d23_tags_v3_keys_sort_bytewise_case_sensitive() {
    let tags = tag_map(&[("b", "1"), ("B", "2"), ("a", "3"), ("A", "4")]);
    assert_stored_tags_hex(
        &tags,
        "7b2241223a2234222c2242223a2232222c2261223a2233222c2262223a2231227d",
    );
}

/// V4: numeric-looking keys sort as text, not as numbers ("10" before "9").
/// Readable: {"10":"y","9":"x","item10":"q","item2":"p"}
#[test]
fn d23_tags_v4_numeric_keys_sort_as_text() {
    let tags = tag_map(&[("9", "x"), ("10", "y"), ("item2", "p"), ("item10", "q")]);
    assert_stored_tags_hex(
        &tags,
        "7b223130223a2279222c2239223a2278222c226974656d3130223a2271222c226974656d32223a2270227d",
    );
}

/// V5: non-ASCII keys sort by UTF-8 bytes. U+FF61 sorts before U+1F600 here,
/// the case where UTF-16 order would put U+1F600 first. Non-ASCII is emitted raw.
/// Readable: {"café":"über","z":"2","é":"1","日本":"3","｡":"5","😀":"4"}
/// Written with \u escapes so the source does not depend on Unicode normalization.
#[test]
fn d23_tags_v5_non_ascii_keys_sort_by_utf8_bytes() {
    let tags = tag_map(&[
        ("\u{e9}", "1"),
        ("z", "2"),
        ("\u{65e5}\u{672c}", "3"),
        ("\u{1F600}", "4"),
        ("\u{ff61}", "5"),
        ("caf\u{e9}", "\u{fc}ber"),
    ]);
    assert_stored_tags_hex(
        &tags,
        "7b22636166c3a9223a22c3bc626572222c227a223a2232222c22c3a9223a2231222c22e697a5e69cac223a2233222c22efbda1223a2235222c22f09f9880223a2234227d",
    );
}

/// V6: escapes exactly as serde_json writes them. `\" \\ \n \t \r \b \f` use the short
/// forms, other U+0000–U+001F use lowercase `\u00XX`, and U+007F is emitted raw.
/// Also covers the empty key and a key containing `/`.
/// Readable: {"":"","bs":"a\\b","ctl":"\n\t\r\b\f\u0001\u001f","del":"<U+007F>","q":"say \"hi\"","sl/key":"/"}
#[test]
fn d23_tags_v6_escapes_and_control_characters() {
    let tags = tag_map(&[
        ("q", "say \"hi\""),
        ("bs", "a\\b"),
        ("ctl", "\n\t\r\u{8}\u{c}\u{1}\u{1f}"),
        ("del", "\u{7f}"),
        ("sl/key", "/"),
        ("", ""),
    ]);
    assert_stored_tags_hex(
        &tags,
        "7b22223a22222c226273223a22615c5c62222c2263746c223a225c6e5c745c725c625c665c75303030315c7530303166222c2264656c223a227f222c2271223a22736179205c2268695c22222c22736c2f6b6579223a222f227d",
    );
}

/// D1: the old Swift form, with an escaped slash and keys not in bytewise order, decodes
/// to the same map as the Rust form. The row is written by insert_metric, then its
/// raw `tags` TEXT is replaced with the old form, and the read goes through the store.
#[test]
fn d23_tags_d1_old_swift_form_decodes_to_same_map() {
    let path = make_temp_path();
    let _files = TempStoreFiles(path.clone());
    let dropbox_id = "rust-test-d23-old-swift-form";

    let store = StatsStore::new(&path).expect("StatsStore::new");
    store.open().expect("open");
    store
        .insert_metric("tags.old-form", 0.0, &BTreeMap::new(), 1_000_000.0, dropbox_id)
        .expect("insert_metric");

    let old_swift_form = r#"{"route":"\/api\/v1\/","A":"4","a":"3"}"#;
    let conn = open_gated(&path);
    conn.execute(
        "UPDATE metric_samples SET tags = ?1 WHERE dropbox_id = ?2",
        [old_swift_form, dropbox_id],
    )
    .expect("raw: rewrite tags to the old Swift form");
    drop(conn);

    let rows = store.query_metrics(Some(dropbox_id)).expect("query_metrics");
    let row = rows.into_iter().next().expect("Expected a row");
    assert_eq!(
        row.tags,
        tag_map(&[("route", "/api/v1/"), ("A", "4"), ("a", "3")]),
        "the old Swift form must decode to the same map in both ports"
    );
    store.close().expect("close");
}
