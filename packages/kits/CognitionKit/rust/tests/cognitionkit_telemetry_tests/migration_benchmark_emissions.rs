// codechi:test rit
use std::sync::Arc;

use crate::serial::global_lock;

use cognition_kit::{run_migration_benchmark, PlanInput};
use intellectus_lib::{Intellectus, NoOpSink, StatSample};

use super::support::{origin, plan, CapturingSink, FakeSubstrate, METRIC_RECIPE_RUN, MIGRATION_NOW_MS};

// MARK: - MigrationBenchmark emissions

/// One run call emits exactly two cognitionkit.recipe.run metrics:
/// one with status "start" and one with status "complete".
#[test]
fn migration_benchmark_emits_start_and_complete() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let mut fake = FakeSubstrate;
    let _ = run_migration_benchmark(&mut fake, &[plan("alpha")], &origin(&["content-a"]), MIGRATION_NOW_MS);

    let metrics = sink.all_named(METRIC_RECIPE_RUN);
    assert_eq!(
        metrics.len(),
        2,
        "run_migration_benchmark must emit exactly 2 metrics; got {}",
        metrics.len()
    );

    let start = metrics.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("start")
                && tags.get("recipe").map(|v| v.as_str()) == Some("migration_benchmark")
        } else {
            false
        }
    });
    let complete = metrics.iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("complete")
                && tags.get("recipe").map(|v| v.as_str()) == Some("migration_benchmark")
        } else {
            false
        }
    });

    assert!(start.is_some(), "must emit a 'start' metric tagged recipe=migration_benchmark");
    assert!(complete.is_some(), "must emit a 'complete' metric tagged recipe=migration_benchmark");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// The step_count tag on the complete metric equals the number of plans
/// benchmarked (plans.len()).
#[test]
fn migration_benchmark_step_count_tag_matches_plan_count() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let plans = vec![plan("alpha"), plan("beta")];
    let mut fake = FakeSubstrate;
    let _ = run_migration_benchmark(&mut fake, &plans, &origin(&["content-a"]), MIGRATION_NOW_MS);

    let complete = sink.all_named(METRIC_RECIPE_RUN).into_iter().find(|s| {
        if let StatSample::Metric { tags, .. } = s {
            tags.get("status").map(|v| v.as_str()) == Some("complete")
        } else {
            false
        }
    });
    assert!(complete.is_some(), "must emit a complete metric");
    if let Some(StatSample::Metric { tags, value, .. }) = complete {
        // Two plans were benchmarked → step_count = "2".
        assert_eq!(
            tags.get("step_count").map(|v| v.as_str()),
            Some("2"),
            "step_count must equal plans.len(); got {:?}", tags.get("step_count")
        );
        assert_eq!(value, 2.0, "metric value must equal plans.len()");
    }

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// Empty plans guard fires before any emit: with monitoring on, a refused run
/// emits no recipe.run metric (SPEC § 11.2). Twin of Swift
/// `migrationBenchmarkNoEmitWhenEmptyPlans`.
#[test]
fn migration_benchmark_no_emit_when_empty_plans() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let mut fake = FakeSubstrate;
    let err = run_migration_benchmark(&mut fake, &[], &origin(&["content"]), MIGRATION_NOW_MS);
    assert!(err.is_err(), "empty plans must return an error");
    assert_eq!(sink.count_named(METRIC_RECIPE_RUN), 0, "a refused run must not emit");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// Over-cap plans are refused before the start metric too. Twin of Swift
/// `migrationBenchmarkNoEmitWhenTooManyPlans`.
#[test]
fn migration_benchmark_no_emit_when_too_many_plans() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let plans: Vec<PlanInput> = (0..=cognition_kit::error::MAX_MIGRATION_PLANS)
        .map(|i| plan(&format!("plan-{i}")))
        .collect();
    let mut fake = FakeSubstrate;
    let err = run_migration_benchmark(&mut fake, &plans, &origin(&["content"]), MIGRATION_NOW_MS);
    assert!(err.is_err(), "over-cap plans must return an error");
    assert_eq!(sink.count_named(METRIC_RECIPE_RUN), 0, "a refused run must not emit");

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
