// codechi:test rit
//! Caller-supplied telemetry timestamp (contract §B, Rust vectors V7, V8, V10).
//!
//! The telemetry `ts` on `neuronkit.tournament.bt_update` and
//! `neuronkit.tournament.competitor_count` is the caller's `now`, not the wall
//! clock. The fitters take `now_epoch_secs: f64` and stamp every metric with
//! it. These tests capture the emitted samples and pin that `ts` equals the
//! injected instant, for the three fitter entry points that reach the
//! Bradley-Terry emission.
//!
//! Each caller-time assertion holds `serial::capture()` around the fitter and
//! its metric checks, restoring the process-wide Intellectus singleton on drop.

use crate::serial;

use std::sync::{Arc, Mutex};

use intellectus_lib::{StatSample, StatsSink};
use neuron_kit::preference_producer::{compute_preference_scores, PreferenceRecord};
use neuron_kit::{bradley_terry, learned_preference, PairwiseOutcome};

/// The instant every vector injects, in epoch seconds.
const T: f64 = 1_000_000.0;

/// Records every received `StatSample`. Thread-safe via `Mutex`.
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    fn new() -> Self {
        CapturingSink {
            samples: Mutex::new(Vec::new()),
        }
    }

    /// Return the first sample with the given metric name, cloned.
    fn first_named(&self, name: &str) -> Option<StatSample> {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .find(|s| {
                if let StatSample::Metric { name: n, .. } = s {
                    n == name
                } else {
                    false
                }
            })
            .cloned()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// Read the `ts` of the first metric with `name`. Panics if none was emitted,
/// because a missing emission is a failure of the telemetry path itself.
fn metric_ts(sink: &CapturingSink, name: &str) -> f64 {
    match sink.first_named(name) {
        Some(StatSample::Metric { ts, .. }) => ts,
        _ => panic!("no {name} metric emitted with monitoring on"),
    }
}

/// A strongly connected 3-competitor circular graph (A→B→C→A). The
/// Bradley-Terry MLE is finite only when every vertex reaches every other.
fn circular_outcomes() -> Vec<PairwiseOutcome> {
    vec![
        PairwiseOutcome::new("A", "B", 3),
        PairwiseOutcome::new("B", "C", 2),
        PairwiseOutcome::new("C", "A", 1),
    ]
}

// ── V7: bradleyTerry stamps both metrics with the caller's now ────────────────

/// V7: `bradley_terry(outcomes, T)` emits `bt_update` and `competitor_count`
/// with `ts == T`. Under the old wall-clock stamp both would carry a 2026
/// epoch, so this fails on value and not only on arity.
#[test]
fn v7_bradley_terry_metric_ts_is_the_caller_now() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let _ = bradley_terry(&circular_outcomes(), T);

    assert_eq!(
        metric_ts(&sink, "neuronkit.tournament.bt_update"),
        T,
        "bt_update ts must be the caller-supplied now",
    );
    assert_eq!(
        metric_ts(&sink, "neuronkit.tournament.competitor_count"),
        T,
        "competitor_count ts must be the caller-supplied now",
    );

    drop(_guard);
}

// ── V8: learnedPreference passes its now through to the fitter ────────────────

/// V8: `learned_preference(records, T)` reaches `bradley_terry` with `T`, so
/// the `bt_update` it emits carries `ts == T`. The records are two rooms with
/// distinct endorsement and dismissal counts, so the fit is non-degenerate.
#[test]
fn v8_learned_preference_bt_update_ts_is_the_caller_now() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let records: Vec<(String, i64, i64)> = vec![
        ("room-a".to_string(), 3, 1),
        ("room-b".to_string(), 0, 2),
    ];
    let _ = learned_preference(&records, T).expect("learned_preference must fit");

    assert_eq!(
        metric_ts(&sink, "neuronkit.tournament.bt_update"),
        T,
        "learned_preference must thread its now into the bt_update ts",
    );

    drop(_guard);
}

// ── V10: computePreferenceScores passes its now through to the fitter ─────────

/// V10: `compute_preference_scores(records, T)` is the public producer that
/// feeds the PreferenceStore. It must thread `T` through `learned_preference`
/// to `bradley_terry`, so the `bt_update` it causes carries `ts == T`. The
/// producer returns only the score map, so the telemetry sink is the only
/// place the instant is observable.
#[test]
fn v10_compute_preference_scores_bt_update_ts_is_the_caller_now() {
    let sink = Arc::new(CapturingSink::new());
    let _guard = serial::capture(Arc::clone(&sink));

    let records = vec![
        PreferenceRecord {
            label: "drawer-a".to_string(),
            endorsements: 2,
            dismissals: 1,
        },
        PreferenceRecord {
            label: "drawer-b".to_string(),
            endorsements: 0,
            dismissals: 3,
        },
    ];
    let _ = compute_preference_scores(&records, T).expect("compute_preference_scores must fit");

    assert_eq!(
        metric_ts(&sink, "neuronkit.tournament.bt_update"),
        T,
        "compute_preference_scores must thread its now into the bt_update ts",
    );

    drop(_guard);
}
