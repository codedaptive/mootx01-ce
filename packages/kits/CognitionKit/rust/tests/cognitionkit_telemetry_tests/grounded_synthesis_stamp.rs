// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use crate::serial::global_lock;

use cognition_kit::run_grounded_synthesis;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};
use neuron_kit::RecallFrameTuning;

use super::support::{coord_with_rows, unconfirmed, CapturingSink, METRIC_RECIPE_RUN};

// MARK: - GroundedSynthesis: recipe-run telemetry stamp

/// The `now` the GroundedSynthesis gate passes to `run_grounded_synthesis`, in
/// epoch MILLISECONDS (production passes `now_millis`). The recipe-run `ts`
/// must be this value divided by 1000, which is 1_234_567_890.0.
const GROUNDED_NOW_MS: i64 = 1_234_567_890_000;

/// run_grounded_synthesis stamps both cognitionkit.recipe.run metrics (the
/// "start" and "complete" pair) with the caller's `now` converted from epoch
/// milliseconds to epoch seconds, as SPEC § 11.1 requires. Each `ts` must equal
/// `now / 1000` exactly. The raw millisecond value must never reach `ts`
/// (a value 1000 times too large), and the wall clock must never be read.
#[test]
fn grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds() {
    let _guard = global_lock();
    // Build estate BEFORE enabling monitoring so setup emissions don't leak.
    let (coord, h) = coord_with_rows(&["hello world"]);

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let _ = run_grounded_synthesis(
        &coord,
        &h,
        unconfirmed(),
        RecallFrameTuning::default(),
        GROUNDED_NOW_MS,
        &HashMap::new(),
        &[],
        None,
        None,
    );

    let metrics = sink.all_named(METRIC_RECIPE_RUN);
    // `ts` of the grounded_synthesis recipe-run metric carrying the given status.
    let recipe_run_ts = |status: &str| -> Option<f64> {
        metrics.iter().find_map(|s| {
            if let StatSample::Metric { ts, tags, .. } = s {
                let tagged = tags.get("status").map(|v| v.as_str()) == Some(status)
                    && tags.get("recipe").map(|v| v.as_str()) == Some("grounded_synthesis");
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
        Some(1_234_567_890.0),
        "start metric ts must be GROUNDED_NOW_MS / 1000 = 1_234_567_890.0; got {start_ts:?}"
    );
    assert_eq!(
        complete_ts,
        Some(1_234_567_890.0),
        "complete metric ts must be GROUNDED_NOW_MS / 1000 = 1_234_567_890.0; got {complete_ts:?}"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
