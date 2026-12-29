// codechi:test rit
use std::sync::Arc;

use crate::serial::global_lock;

use cognition_kit::{run_migration_benchmark, run_migration_benchmark_sqlite};
use intellectus_lib::{Intellectus, NoOpSink, StatSample};

use super::support::{origin, plan, CapturingSink, FakeSubstrate, ScratchDb, METRIC_RECIPE_RUN, MIGRATION_NOW_MS};

// MARK: - MigrationBenchmark: recipe-run telemetry stamp

/// run_migration_benchmark stamps both cognitionkit.recipe.run metrics for the
/// migration recipe with the caller's `now`, converted from epoch milliseconds to
/// epoch seconds: each `ts` equals MIGRATION_NOW_MS / 1000 exactly, and the wall
/// clock is never read. The caller's clock is the only clock.
#[test]
fn migration_benchmark_recipe_run_ts_is_caller_now_in_seconds() {
    let _guard = global_lock();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let mut fake = FakeSubstrate;
    let _ = run_migration_benchmark(
        &mut fake,
        &[plan("alpha")],
        &origin(&["content-a"]),
        MIGRATION_NOW_MS,
    )
    .expect("in-memory migration run must succeed on a clean plan");

    let metrics = sink.all_named(METRIC_RECIPE_RUN);
    // `ts` of the migration_benchmark recipe-run metric carrying the given status.
    let recipe_run_ts = |status: &str| -> Option<f64> {
        metrics.iter().find_map(|s| {
            if let StatSample::Metric { ts, tags, .. } = s {
                let tagged = tags.get("status").map(|v| v.as_str()) == Some(status)
                    && tags.get("recipe").map(|v| v.as_str()) == Some("migration_benchmark");
                if tagged {
                    return Some(*ts);
                }
            }
            None
        })
    };

    let start_ts = recipe_run_ts("start");
    let complete_ts = recipe_run_ts("complete");
    assert_eq!(
        start_ts,
        Some(1_700_000_000.0),
        "start metric ts must be MIGRATION_NOW_MS / 1000 = 1_700_000_000.0; got {start_ts:?}"
    );
    assert_eq!(
        complete_ts,
        Some(1_700_000_000.0),
        "complete metric ts must be MIGRATION_NOW_MS / 1000 = 1_700_000_000.0; got {complete_ts:?}"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}

/// The production SQLite entry point (`run_migration_benchmark_sqlite`, signature
/// unchanged) stamps both cognitionkit.recipe.run metrics for the migration recipe
/// with the caller's `now` converted from epoch milliseconds to epoch seconds, so
/// each `ts` equals MIGRATION_NOW_MS / 1000 exactly and never the wall clock. The
/// caller's clock is the only clock.
/// The estate is created inside the call, so monitoring is enabled before it runs.
///
/// Rust only: Swift has no SQLite entry point, so this test has no Swift twin.
#[test]
fn migration_benchmark_sqlite_recipe_run_ts_is_caller_now_in_seconds() {
    let _guard = global_lock();
    let db = ScratchDb::new("migration_ts");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = run_migration_benchmark_sqlite(
        db.path(),
        "test-owner",
        MIGRATION_NOW_MS,
        &[plan("alpha")],
        &origin(&["content-a"]),
    )
    .expect("sqlite migration run must succeed on a clean plan");

    let metrics = sink.all_named(METRIC_RECIPE_RUN);
    // `ts` of the migration_benchmark recipe-run metric carrying the given status.
    let recipe_run_ts = |status: &str| -> Option<f64> {
        metrics.iter().find_map(|s| {
            if let StatSample::Metric { ts, tags, .. } = s {
                let tagged = tags.get("status").map(|v| v.as_str()) == Some(status)
                    && tags.get("recipe").map(|v| v.as_str()) == Some("migration_benchmark");
                if tagged {
                    return Some(*ts);
                }
            }
            None
        })
    };

    let start_ts = recipe_run_ts("start");
    let complete_ts = recipe_run_ts("complete");
    assert_eq!(
        start_ts,
        Some(1_700_000_000.0),
        "start metric ts must be MIGRATION_NOW_MS / 1000 = 1_700_000_000.0; got {start_ts:?}"
    );
    assert_eq!(
        complete_ts,
        Some(1_700_000_000.0),
        "complete metric ts must be MIGRATION_NOW_MS / 1000 = 1_700_000_000.0; got {complete_ts:?}"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
