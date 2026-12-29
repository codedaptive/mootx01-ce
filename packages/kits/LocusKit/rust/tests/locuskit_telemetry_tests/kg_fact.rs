// codechi:test rit
//! `add_kg_fact`, `kg_facts_for_drawer` and `all_kg_facts` emit metrics.
//!
//! §4 KGFact emissions

use std::sync::Arc;

use intellectus_lib::{Intellectus, StatSample};
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{
    CapturingSink, TelemetryReset, estate_tag_of, make_fresh_store, sample_drawer, sample_kgfact,
    tid,
};

/// add_kg_fact emits kgfact.add_count when enabled.
#[test]
fn add_kg_fact_emits_add_count_when_enabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    // Insert drawer with monitoring off (setup).
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("kd1"), 1_000_000).expect("add_drawer");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    store.add_kg_fact(&sample_kgfact("f1", "kd1"))
        .expect("add_kg_fact must succeed");

    let add_count = sink.count_for_estate("locuskit.kgfact.add_count", &estate);
    assert_eq!(add_count, 1,
        "add_kg_fact must emit 1 kgfact.add_count for estate {}; got {}", estate, add_count);
}

/// kg_facts_for_drawer emits query_result_count with query="drawer".
#[test]
fn kg_facts_for_drawer_emits_result_count_with_drawer_tag() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("kd1"), 1_000_000).expect("add_drawer");
    store.add_kg_fact(&sample_kgfact("f1", "kd1")).expect("add_kg_fact f1");
    store.add_kg_fact(&sample_kgfact("f2", "kd1")).expect("add_kg_fact f2");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let facts = store.kg_facts_for_drawer(&tid("kd1")).expect("kg_facts_for_drawer must succeed");

    let rc_samples = sink.samples_for_estate("locuskit.kgfact.query_result_count", &estate);
    if let Some(StatSample::Metric { value, tags, .. }) = rc_samples.first() {
        assert_eq!(tags.get("query").map(|s| s.as_str()), Some("drawer"),
            "kg_facts_for_drawer must carry query=drawer tag; got {:?}", tags.get("query"));
        assert_eq!(*value, facts.len() as f64,
            "query_result_count must equal fact count; got {}, expected {}", value, facts.len());
    } else {
        panic!("expected Metric sample for kgfact.query_result_count in estate {}", estate);
    }
}

/// all_kg_facts emits query_result_count with query="all".
#[test]
fn all_kg_facts_emits_result_count_with_all_tag() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("kd1"), 1_000_000).expect("add_drawer");
    store.add_kg_fact(&sample_kgfact("g1", "kd1")).expect("add_kg_fact");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = store.all_kg_facts().expect("all_kg_facts must succeed");

    let rc_samples = sink.samples_for_estate("locuskit.kgfact.query_result_count", &estate);
    if let Some(StatSample::Metric { tags, .. }) = rc_samples.first() {
        assert_eq!(tags.get("query").map(|s| s.as_str()), Some("all"),
            "all_kg_facts must carry query=all tag; got {:?}", tags.get("query"));
    } else {
        panic!("expected Metric sample for kgfact.query_result_count from all_kg_facts in estate {}", estate);
    }
}
