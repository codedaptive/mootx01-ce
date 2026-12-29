// codechi:test rit
//! No metric is emitted while monitoring is off.
//!
//! §1 Disabled gate

use std::sync::Arc;

use intellectus_lib::Intellectus;
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{
    CapturingSink, TelemetryReset, estate_tag_of, make_fresh_store, sample_drawer, sample_kgfact,
    sample_tunnel,
};

/// add_drawer must not emit when monitoring is disabled.
#[test]
fn add_drawer_no_metric_when_disabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let store = make_fresh_store();
    store.add_drawer(&sample_drawer("d1"), 1_000_000)
        .expect("add_drawer must succeed");

    assert_eq!(sink.count_for_estate_tag(&estate_tag_of(&store)), 0,
        "add_drawer must not emit when monitoring is disabled; got {}", sink.count_for_estate_tag(&estate_tag_of(&store)));
}

/// drawers_in_wing must not emit when monitoring is disabled.
#[test]
fn drawers_in_wing_no_metric_when_disabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    // Insert drawer before installing monitoring sink.
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("d1"), 1_000_000)
        .expect("add_drawer must succeed");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let _ = store.drawers_in_wing("wing-tel")
        .expect("drawers_in_wing must succeed");

    assert_eq!(sink.count_for_estate_tag(&estate_tag_of(&store)), 0,
        "drawers_in_wing must not emit when monitoring is disabled; got {}", sink.count_for_estate_tag(&estate_tag_of(&store)));
}

/// add_tunnel must not emit when monitoring is disabled.
#[test]
fn add_tunnel_no_metric_when_disabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("t1"), 1_000_000).expect("add_drawer t1");
    store.add_drawer(&sample_drawer("t2"), 1_000_001).expect("add_drawer t2");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    store.add_tunnel(&sample_tunnel("t1", "t2"))
        .expect("add_tunnel must succeed");

    assert_eq!(sink.count_for_estate_tag(&estate_tag_of(&store)), 0,
        "add_tunnel must not emit when monitoring is disabled; got {}", sink.count_for_estate_tag(&estate_tag_of(&store)));
}

/// add_kg_fact must not emit when monitoring is disabled.
#[test]
fn add_kg_fact_no_metric_when_disabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("kd1"), 1_000_000).expect("add_drawer");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    store.add_kg_fact(&sample_kgfact("f1", "kd1"))
        .expect("add_kg_fact must succeed");

    assert_eq!(sink.count_for_estate_tag(&estate_tag_of(&store)), 0,
        "add_kg_fact must not emit when monitoring is disabled; got {}", sink.count_for_estate_tag(&estate_tag_of(&store)));
}
