// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use crate::serial::global_lock;

use intellectus_lib::{Intellectus, NoOpSink};

use cognition_kit::{run_grounded_synthesis, run_migration_benchmark};
use neuron_kit::RecallFrameTuning;

use super::support::{
    coord_with_rows, origin, plan, unconfirmed, CapturingSink, FakeSubstrate, METRIC_RECIPE_RUN, MIGRATION_NOW_MS, NOW,
};

// MARK: - Disabled gate

/// With monitoring OFF, run_grounded_synthesis must not emit any metrics.
#[test]
fn grounded_synthesis_emits_nothing_when_disabled() {
    let _guard = global_lock();
    // Build estate BEFORE enabling monitoring so setup emissions don't leak.
    let (coord, h) = coord_with_rows(&["hello world"]);

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let _ = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &HashMap::new(),
        &[],
        None,
        None,
    );

    assert_eq!(
        sink.count_named(METRIC_RECIPE_RUN),
        0,
        "run_grounded_synthesis must not emit when monitoring is disabled"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// With monitoring OFF, run_migration_benchmark must not emit any metrics.
#[test]
fn migration_benchmark_emits_nothing_when_disabled() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(false);

    let mut fake = FakeSubstrate;
    let _ = run_migration_benchmark(&mut fake, &[plan("alpha")], &origin(&["content-a"]), MIGRATION_NOW_MS);

    assert_eq!(
        sink.count_named(METRIC_RECIPE_RUN),
        0,
        "run_migration_benchmark must not emit when monitoring is disabled"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
