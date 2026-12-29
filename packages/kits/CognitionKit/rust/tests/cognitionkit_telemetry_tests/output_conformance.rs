// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use crate::serial::global_lock;

use cognition_kit::{run_grounded_synthesis, run_migration_benchmark};
use intellectus_lib::{Intellectus, NoOpSink};
use neuron_kit::RecallFrameTuning;

use super::support::{
    coord_with_rows, origin, plan, unconfirmed, CapturingSink, FakeSubstrate, METRIC_RECIPE_RUN, MIGRATION_NOW_MS, NOW,
};

// MARK: - Conformance gate (C-Det)

/// run_grounded_synthesis: selected output fields (drawer_count, context.summary,
/// context.patterns) are identical whether monitoring is ON or OFF. The full
/// GroundedOutput/ContextDocument value is not compared — only these three fields.
#[test]
fn grounded_synthesis_output_identical_with_and_without_telemetry() {
    let _guard = global_lock();
    // ONE estate for both runs: the telemetry-equivalence invariant is about
    // monitoring not changing the computed output, so both paths must read the
    // SAME input. (Two separate estates would assign distinct parent_node_ids,
    // and the node-tree summary names the dominant parent node — so different
    // estates legitimately yield different summaries.)
    let (coord, h) = coord_with_rows(&["the cat sat on the mat", "a dog barked"]);

    // OFF path.
    Intellectus::set_enabled(false);
    let out_off = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &HashMap::new(),
        &[],
        None,
        None,
    )
    .expect("off-path run");

    // ON path — same estate.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let out_on = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        NOW,
        &HashMap::new(),
        &[],
        None,
        None,
    )
    .expect("on-path run");

    // Outputs must be structurally identical.
    assert_eq!(
        out_off.drawer_count, out_on.drawer_count,
        "drawer_count must be identical regardless of monitoring state"
    );
    assert_eq!(
        out_off.context.summary, out_on.context.summary,
        "context.summary must be identical regardless of monitoring state"
    );
    assert_eq!(
        out_off.context.patterns, out_on.context.patterns,
        "context.patterns must be identical regardless of monitoring state"
    );

    // ON path emitted metrics (proves the on-path was active).
    assert!(
        sink.count_named(METRIC_RECIPE_RUN) > 0,
        "monitoring-on path must have emitted metrics"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// run_migration_benchmark: winner and ranking/disqualified/plan_results lengths
/// are identical whether monitoring is ON or OFF. Entry contents are not compared.
#[test]
fn migration_benchmark_output_identical_with_and_without_telemetry() {
    let _guard = global_lock();
    let plans_vec = vec![plan("flat"), plan("nested")];
    let origin_vec = origin(&["alpha", "beta", "gamma"]);

    // OFF path.
    Intellectus::set_enabled(false);
    let mut fake_off = FakeSubstrate;
    let out_off =
        run_migration_benchmark(&mut fake_off, &plans_vec, &origin_vec, MIGRATION_NOW_MS).expect("off-path run");

    // ON path.
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);
    let mut fake_on = FakeSubstrate;
    let out_on =
        run_migration_benchmark(&mut fake_on, &plans_vec, &origin_vec, MIGRATION_NOW_MS).expect("on-path run");

    // Compare winner and collection lengths; full entry contents are not asserted.
    assert_eq!(
        out_off.winner, out_on.winner,
        "winner must be identical regardless of monitoring state"
    );
    assert_eq!(
        out_off.rankings.len(),
        out_on.rankings.len(),
        "rankings length must be identical"
    );
    assert_eq!(
        out_off.disqualified.len(),
        out_on.disqualified.len(),
        "disqualified length must be identical"
    );
    assert_eq!(
        out_off.plan_results.len(),
        out_on.plan_results.len(),
        "plan_results length must be identical"
    );

    // ON path emitted metrics.
    assert!(
        sink.count_named(METRIC_RECIPE_RUN) > 0,
        "monitoring-on path must have emitted metrics"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
