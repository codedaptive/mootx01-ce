// codechi:test rit
//! §3 and §4: metric names, tags and values, and StorageStats with monitoring off and on.

use crate::serial::global_lock;
use std::sync::Arc;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};
use persistence_kit::{report_storage_stats, Storage, StorageIntrospection};

use super::support::*;

// ─────────────────────────────────────────────────────────────────────────────
// §3 Metric shapes
// ─────────────────────────────────────────────────────────────────────────────

/// size_bytes metric must carry kit=PersistenceKit and estate tags.
#[test]
fn size_bytes_carries_correct_tags() {
    let _guard = global_lock();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let estate_id = "my-test-estate";
    let storage = make_storage();
    report_storage_stats(&storage, estate_id, 1_700_000_000);

    let sample = sink.find_named("persistence.db.size_bytes");
    assert!(sample.is_some(), "expected persistence.db.size_bytes metric");

    if let Some(StatSample::Metric { name, value, tags, ts }) = sample {
        assert_eq!(name, "persistence.db.size_bytes");
        assert!(value >= 0.0, "size_bytes must be non-negative; got {value}");
        assert_eq!(tags.get("kit").map(|s| s.as_str()), Some("PersistenceKit"),
            "must carry kit=PersistenceKit tag");
        assert_eq!(tags.get("estate").map(|s| s.as_str()), Some(estate_id),
            "must carry estate={estate_id} tag");
        assert!((ts - 1_700_000_000_f64).abs() < 1.0,
            "ts must equal now_secs as f64; got {ts}");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// SQLite-specific metrics must not be emitted for the InMemory backend.
/// InMemory sets page_size/page_count/wal_frame_count to None — those metrics
/// must be absent.
#[test]
fn sqlite_specific_metrics_absent_for_inmemory() {
    let _guard = global_lock();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let storage = make_storage();
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let samples = sink.all_samples();
    let sqlite_names = [
        "persistence.db.page_size",
        "persistence.db.page_count",
        "persistence.db.freelist_pages",
        "persistence.db.wal_frames",
        "persistence.db.lock_contention",
    ];
    for sqlite_name in &sqlite_names {
        let found = samples.iter().any(|s| {
            matches!(s, StatSample::Metric { name, .. } if name == sqlite_name)
        });
        assert!(!found, "{sqlite_name} must not be emitted for InMemory backend");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// blob_count metric must reflect the number of stored blobs.
#[test]
fn blob_count_reflects_stored_blobs() {
    let _guard = global_lock();

    let storage = make_storage();

    // Add blobs with monitoring off.
    Intellectus::set_enabled(false);
    storage.blob_store().put("k1", b"hello").unwrap();
    storage.blob_store().put("k2", b"world").unwrap();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let blob_metric = sink.find_named("persistence.db.blob_count");
    assert!(blob_metric.is_some(), "expected persistence.db.blob_count metric");

    if let Some(StatSample::Metric { value, .. }) = blob_metric {
        assert!((value - 2.0).abs() < 1e-9, "blob_count must equal 2; got {value}");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

// ─────────────────────────────────────────────────────────────────────────────
// §4 Conformance gate
// ─────────────────────────────────────────────────────────────────────────────

/// StorageStats is identical with monitoring disabled and enabled.
/// report_storage_stats must not alter any StorageStats field value.
#[test]
fn stats_identical_with_monitoring_off_and_on() {
    let _guard = global_lock();

    // --- Monitoring OFF ---
    Intellectus::set_enabled(false);
    let storage_off = make_storage();
    report_storage_stats(&storage_off, "off-estate", 1_700_000_000);
    let stats_off = storage_off.stats(1_700_000_000).unwrap();

    // --- Monitoring ON ---
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let storage_on = make_storage();
    report_storage_stats(&storage_on, "on-estate", 1_700_000_000);
    let stats_on = storage_on.stats(1_700_000_000).unwrap();

    // Both fresh InMemory stores must have structurally identical stats.
    assert_eq!(stats_off.row_count, stats_on.row_count,
        "row_count must be equal; off={:?} on={:?}", stats_off.row_count, stats_on.row_count);
    assert_eq!(stats_off.blob_count, stats_on.blob_count, "blob_count must be equal");
    assert_eq!(stats_off.captured_at_secs, stats_on.captured_at_secs,
        "captured_at_secs must be equal");

    // Metrics were emitted on the ON path.
    let count = sink.count_prefix("persistence.db.");
    assert!(count > 0,
        "at least one persistence.db.* metric must be emitted when monitoring is enabled");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// report_storage_stats must not modify storage state.
/// Row/blob counts must be identical before and after the call.
#[test]
fn report_storage_stats_does_not_modify_storage() {
    let _guard = global_lock();

    let storage = make_storage();
    let now = 1_700_000_000_i64;

    let before = storage.stats(now).unwrap();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    report_storage_stats(&storage, "test-estate", now);
    Intellectus::set_enabled(false);

    let after = storage.stats(now).unwrap();

    assert_eq!(before.row_count, after.row_count,
        "row_count must be unchanged by report_storage_stats");
    assert_eq!(before.blob_count, after.blob_count,
        "blob_count must be unchanged by report_storage_stats");

    Intellectus::install(Arc::new(NoOpSink));
}
