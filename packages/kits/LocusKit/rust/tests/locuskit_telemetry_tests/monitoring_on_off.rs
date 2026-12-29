// codechi:test rit
//! Results agree with monitoring on and off.
//!
//! §6 Conformance — success and queried drawer IDs agree with monitoring on vs off

use std::sync::Arc;

use intellectus_lib::Intellectus;
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, estate_tag_of, make_fresh_store, sample_drawer};

/// add_drawer result is identical (Ok) with monitoring on and off.
#[test]
fn add_drawer_result_identical_with_monitoring_on_and_off() {
    let _guard = global_lock();
    let _reset = TelemetryReset;

    // OFF path.
    Intellectus::set_enabled(false);
    let store_off = make_fresh_store();
    let result_off = store_off.add_drawer(&sample_drawer("conf1"), 1_000_000);

    // ON path.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let store_on = make_fresh_store();
    let result_on = store_on.add_drawer(&sample_drawer("conf1"), 1_000_000);

    // Both must succeed (Ok variant).
    assert!(result_off.is_ok(), "add_drawer must succeed with monitoring off");
    assert!(result_on.is_ok(), "add_drawer must succeed with monitoring on");
    // Confirm monitoring was active by checking at least one metric emitted.
    assert!(sink.count_for_estate_tag(&estate_tag_of(&store_on)) > 0, "at least one metric must be emitted when monitoring is on");
}

/// drawers_in_wing results are identical with monitoring on and off.
/// Set equality (not order) is asserted because two separate in-memory
/// stores do not guarantee identical insertion ordering.
#[test]
fn drawers_in_wing_results_identical_with_monitoring_on_and_off() {
    let _guard = global_lock();
    let _reset = TelemetryReset;

    // OFF path.
    Intellectus::set_enabled(false);
    let store_off = make_fresh_store();
    store_off.add_drawer(&sample_drawer("cr1"), 1_000_000).expect("add cr1 off");
    store_off.add_drawer(&sample_drawer("cr2"), 1_000_001).expect("add cr2 off");
    let rows_off = store_off.drawers_in_wing("wing-tel").expect("query off");

    // ON path.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let store_on = make_fresh_store();
    store_on.add_drawer(&sample_drawer("cr1"), 1_000_000).expect("add cr1 on");
    store_on.add_drawer(&sample_drawer("cr2"), 1_000_001).expect("add cr2 on");
    let rows_on = store_on.drawers_in_wing("wing-tel").expect("query on");

    assert_eq!(rows_off.len(), rows_on.len(),
        "drawers_in_wing must return same count with monitoring off and on");

    // Set equality: same IDs, possibly different order.
    let ids_off: std::collections::HashSet<String> = rows_off.iter().map(|d| d.id.clone()).collect();
    let ids_on: std::collections::HashSet<String> = rows_on.iter().map(|d| d.id.clone()).collect();
    assert_eq!(ids_off, ids_on,
        "drawers_in_wing must return same drawer IDs regardless of monitoring state");

    // Confirm monitoring was active.
    assert!(sink.count_for_estate_tag(&estate_tag_of(&store_on)) > 0, "at least one metric must be emitted when monitoring is on");
}
