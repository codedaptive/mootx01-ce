// codechi:test rit
//! `add_drawer` emits `capture_latency_ms` and `capture_count`.
//!
//! §2 Drawer capture emissions

use std::sync::Arc;

use intellectus_lib::{Intellectus, StatSample};
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, estate_tag_of, make_fresh_store, sample_drawer};

/// add_drawer emits capture_latency_ms and capture_count when enabled.
/// Estate-filtered to isolate from concurrent tests on other stores.
#[test]
fn add_drawer_emits_capture_metrics_when_enabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    store.add_drawer(&sample_drawer("d1"), 1_000_000)
        .expect("add_drawer must succeed");

    // Filter by estate to exclude emissions from concurrent tests on other stores.
    let latency_count = sink.count_for_estate("locuskit.drawer.capture_latency_ms", &estate);
    let capture_count = sink.count_for_estate("locuskit.drawer.capture_count", &estate);
    assert_eq!(latency_count, 1,
        "add_drawer must emit exactly 1 capture_latency_ms for estate {}; got {}", estate, latency_count);
    assert_eq!(capture_count, 1,
        "add_drawer must emit exactly 1 capture_count for estate {}; got {}", estate, capture_count);
}

/// capture_count value is 1.0 per call.
#[test]
fn add_drawer_capture_count_value_is_one() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    store.add_drawer(&sample_drawer("d1"), 1_000_000)
        .expect("add_drawer must succeed");

    let samples = sink.samples_for_estate("locuskit.drawer.capture_count", &estate);
    assert_eq!(samples.len(), 1, "expected exactly one capture_count sample for estate {}", estate);
    if let Some(StatSample::Metric { value, .. }) = samples.first() {
        assert_eq!(*value, 1.0, "capture_count must be 1.0; got {}", value);
    } else {
        panic!("expected Metric sample; got {:?}", samples.first());
    }
}

/// Two add_drawer calls emit two capture_count metrics for the same estate.
#[test]
fn two_add_drawer_calls_emit_two_capture_count_metrics() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    store.add_drawer(&sample_drawer("a1"), 1_000_000).expect("add_drawer a1");
    store.add_drawer(&sample_drawer("a2"), 1_000_001).expect("add_drawer a2");

    // Filter by estate to exclude any concurrent test emissions on other stores.
    let capture_count = sink.count_for_estate("locuskit.drawer.capture_count", &estate);
    assert_eq!(capture_count, 2,
        "two add_drawer calls must produce 2 capture_count for estate {}; got {}", estate, capture_count);
}

/// capture_latency_ms is non-negative.
#[test]
fn capture_latency_ms_is_non_negative() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    store.add_drawer(&sample_drawer("d1"), 1_000_000)
        .expect("add_drawer must succeed");

    let samples = sink.samples_for_estate("locuskit.drawer.capture_latency_ms", &estate);
    assert_eq!(samples.len(), 1, "expected one capture_latency_ms sample for estate {}", estate);
    if let Some(StatSample::Metric { value, .. }) = samples.first() {
        assert!(*value >= 0.0, "capture_latency_ms must be non-negative; got {}", value);
    } else {
        panic!("expected Metric sample; got {:?}", samples.first());
    }
}
