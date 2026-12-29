// codechi:test rit
use std::sync::Arc;

use crate::serial::global_lock;

use cognition_kit::run_bias;
use intellectus_lib::{Intellectus, NoOpSink, StatSample};

use super::support::{coord_with_rows, CapturingSink};

// MARK: - Bias: Bradley-Terry telemetry stamp

/// The `now` the Bias gate passes to `run_bias`, in epoch MILLISECONDS (the
/// recall clock's unit). `run_bias` converts it to seconds for the fitter's
/// telemetry, so the `bt_update` `ts` must be exactly 1_234_567_890.0.
const BIAS_NOW_MS: i64 = 1_234_567_890_000;

/// run_bias fits its learned preference with the caller's `now`, converted from
/// epoch milliseconds to epoch seconds, so the Bradley-Terry `bt_update` metric
/// carries `ts == now / 1000` and never the wall clock. The caller's clock is the
/// only clock: it is read once at the access surface and passed down as `now`.
#[test]
fn run_bias_bt_update_ts_is_caller_now_in_seconds() {
    let _guard = global_lock();
    // One captured drawer gives one active room, so learned_preference fits and
    // emits. Build the estate BEFORE enabling monitoring.
    let (coord, h) = coord_with_rows(&["hello world"]);

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let report = run_bias(&coord, &h, &[], BIAS_NOW_MS);
    assert!(report.is_ok(), "run_bias must succeed on a one-room estate");

    let bt_ts: Vec<f64> = sink
        .all_named("neuronkit.tournament.bt_update")
        .iter()
        .filter_map(|s| {
            if let StatSample::Metric { ts, .. } = s {
                Some(*ts)
            } else {
                None
            }
        })
        .collect();
    assert!(
        !bt_ts.is_empty(),
        "run_bias must emit neuronkit.tournament.bt_update through learned_preference"
    );
    assert!(
        bt_ts.iter().all(|&t| t == 1_234_567_890.0),
        "every bt_update ts must be BIAS_NOW_MS / 1000 = 1_234_567_890.0; got {bt_ts:?}"
    );

    Intellectus::set_enabled(false);
    Intellectus::install(Arc::new(NoOpSink));
}
