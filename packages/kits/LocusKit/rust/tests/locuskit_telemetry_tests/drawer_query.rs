// codechi:test rit
//! `drawers_in_wing` and `all_drawers` emit query metrics.
//!
//! §3 Drawer query emissions

use std::sync::Arc;

use intellectus_lib::{Intellectus, StatSample};
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, estate_tag_of, make_fresh_store, sample_drawer};

/// drawers_in_wing emits query_latency_ms and query_result_count.
#[test]
fn drawers_in_wing_emits_query_metrics() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    // Insert drawers with monitoring off to isolate query-only metrics.
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("q1"), 1_000_000).expect("add_drawer q1");
    store.add_drawer(&sample_drawer("q2"), 1_000_001).expect("add_drawer q2");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let results = store.drawers_in_wing("wing-tel").expect("drawers_in_wing must succeed");

    let latency_count = sink.count_for_estate("locuskit.drawer.query_latency_ms", &estate);
    let result_count_count = sink.count_for_estate("locuskit.drawer.query_result_count", &estate);
    assert_eq!(latency_count, 1,
        "drawers_in_wing must emit 1 query_latency_ms for estate {}; got {}", estate, latency_count);
    assert_eq!(result_count_count, 1,
        "drawers_in_wing must emit 1 query_result_count for estate {}; got {}", estate, result_count_count);

    // result_count value must match actual count returned.
    let rc_samples = sink.samples_for_estate("locuskit.drawer.query_result_count", &estate);
    if let Some(StatSample::Metric { value, tags, .. }) = rc_samples.first() {
        assert_eq!(*value, results.len() as f64,
            "query_result_count must equal actual result count; got {}, expected {}", value, results.len());
        assert_eq!(tags.get("query").map(|s| s.as_str()), Some("wing"),
            "drawers_in_wing must carry query=wing tag; got {:?}", tags.get("query"));
    } else {
        panic!("expected Metric sample for query_result_count in estate {}", estate);
    }
}

/// all_drawers emits query_result_count with query="all".
#[test]
fn all_drawers_emits_query_result_count_with_all_tag() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("all1"), 1_000_000).expect("add_drawer all1");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = store.all_drawers().expect("all_drawers must succeed");

    let rc_samples = sink.samples_for_estate("locuskit.drawer.query_result_count", &estate);
    if let Some(StatSample::Metric { tags, .. }) = rc_samples.first() {
        assert_eq!(tags.get("query").map(|s| s.as_str()), Some("all"),
            "all_drawers must carry query=all tag; got {:?}", tags.get("query"));
    } else {
        panic!("expected Metric sample for query_result_count from all_drawers in estate {}", estate);
    }
}
