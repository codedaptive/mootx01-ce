// codechi:test rit
//! §1 and §2: report_storage_stats with monitoring off and on.

use crate::serial::global_lock;
use std::sync::Arc;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};
use persistence_kit::{report_storage_stats, Storage, StorageIntrospection, TypedValue};
use uuid::Uuid;

use super::support::*;

// ─────────────────────────────────────────────────────────────────────────────
// §1 Disabled gate
// ─────────────────────────────────────────────────────────────────────────────

/// report_storage_stats must not emit when monitoring is disabled.
#[test]
fn report_does_not_emit_when_monitoring_disabled() {
    let _guard = global_lock();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let storage = make_storage();
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let count = sink.count_prefix("persistence.db.");
    assert_eq!(count, 0,
        "report_storage_stats must not emit when monitoring is disabled; got {count}");

    // Restore defaults.
    Intellectus::install(Arc::new(NoOpSink));
}

/// StorageStats result is unchanged when monitoring is disabled.
#[test]
fn stats_result_unchanged_when_disabled() {
    let _guard = global_lock();

    Intellectus::set_enabled(false);
    let storage = make_storage();

    // Call report_storage_stats with monitoring off — stats() result must be unaffected.
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let stats = storage.stats(1_700_000_000).unwrap();
    assert_eq!(stats.captured_at_secs, 1_700_000_000,
        "captured_at_secs must match the injected timestamp");
    assert_eq!(stats.row_count, Some(0), "row_count must be 0 on empty storage");

    Intellectus::install(Arc::new(NoOpSink));
}

// ─────────────────────────────────────────────────────────────────────────────
// §2 Enabled gate
// ─────────────────────────────────────────────────────────────────────────────

/// report_storage_stats must emit at least one persistence.db.* metric when enabled.
#[test]
fn report_emits_metrics_when_monitoring_enabled() {
    let _guard = global_lock();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let storage = make_storage();
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let count = sink.count_prefix("persistence.db.");
    assert!(count > 0,
        "report_storage_stats must emit at least one persistence.db.* metric when enabled; got {count}");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// report_storage_stats must emit exactly one persistence.db.size_bytes metric.
#[test]
fn report_emits_size_bytes() {
    let _guard = global_lock();

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let storage = make_storage();
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let size_count = sink.all_samples().iter().filter(|s| {
        matches!(s, StatSample::Metric { name, .. } if name == "persistence.db.size_bytes")
    }).count();
    assert_eq!(size_count, 1,
        "must emit exactly one persistence.db.size_bytes; got {size_count}");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// row_count metric must equal the number of inserted rows.
#[test]
fn report_emits_row_count_after_inserts() {
    let _guard = global_lock();

    let storage = make_storage();

    // Insert rows with monitoring off.
    Intellectus::set_enabled(false);
    for _ in 0..3 {
        let mut values = std::collections::BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
        values.insert("payload".to_string(), TypedValue::Text("hello".to_string()));
        storage.row_store().insert("items", values).unwrap();
    }

    // Enable monitoring and call report_storage_stats.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    report_storage_stats(&storage, "test-estate", 1_700_000_000);

    let row_count_metric = sink.find_named("persistence.db.row_count");
    assert!(row_count_metric.is_some(), "must emit persistence.db.row_count after inserts");

    if let Some(StatSample::Metric { value, .. }) = row_count_metric {
        assert!((value - 3.0).abs() < 1e-9,
            "row_count must equal 3 (one per insert); got {value}");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
