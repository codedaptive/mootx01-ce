// codechi:test rit
//! Capture telemetry carries the caller's `now`; these tests hold the global lock.

use std::sync::{Arc, Mutex};

use intellectus_lib::{EventKind, Intellectus, NoOpSink, StatSample, StatsSink};

use crate::serial::global_lock;
use super::support::{CAPTURE_DATE, NOW, frame, open};

/// Keeps every telemetry sample the process emits while a telemetry test holds the lock.
#[derive(Default)]
struct SampleSink {
    samples: Mutex<Vec<StatSample>>,
}

impl SampleSink {
    fn all(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for SampleSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

/// Declared after the lock guard, so it runs before the lock is released, even
/// when an assertion panics. Restores the disabled state and the no-op sink.
struct TelemetryReset;

impl Drop for TelemetryReset {
    fn drop(&mut self) {
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

/// The timestamps of the capture events one estate emitted, in order.
fn capture_event_times(samples: &[StatSample], estate_tag: &str) -> Vec<f64> {
    samples
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Event { kind: EventKind::Capture, estate, ts, .. } if estate == estate_tag => Some(*ts),
            _ => None,
        })
        .collect()
}

/// The timestamps of the capture metrics one estate emitted, in order.
fn capture_metric_times(samples: &[StatSample], estate_tag: &str) -> Vec<f64> {
    samples
        .iter()
        .filter_map(|sample| match sample {
            StatSample::Metric { name, tags, ts, .. }
                if name.starts_with("locuskit.drawer.capture_")
                    && tags.get("estate").map(String::as_str) == Some(estate_tag) => Some(*ts),
            _ => None,
        })
        .collect()
}

#[test]
fn capture_telemetry_uses_caller_now() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(SampleSink::default());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let (estate, _store) = open();
    let estate_tag = estate.estate_uuid().to_string();
    estate.capture(frame("telemetry note", "Desk"), NOW).expect("capture");

    let samples = sink.all();
    let instant = NOW as f64 / 1000.0;
    assert_eq!(
        capture_event_times(&samples, &estate_tag),
        vec![instant],
        "one capture event, at the caller's now"
    );
    let metric_times = capture_metric_times(&samples, &estate_tag);
    assert!(!metric_times.is_empty(), "a capture emits its drawer metrics");
    assert!(
        metric_times.iter().all(|&ts| ts == instant),
        "metric timestamps {metric_times:?} must all be {instant}"
    );
}

#[test]
fn capture_batch_telemetry_uses_caller_now() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(SampleSink::default());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let (estate, _store) = open();
    let estate_tag = estate.estate_uuid().to_string();
    let mut dated = frame("telemetry two", "Desk");
    dated.capture_date = Some(CAPTURE_DATE);
    estate
        .capture_batch(vec![frame("telemetry one", "Desk"), dated], NOW)
        .expect("batch");

    let instant = NOW as f64 / 1000.0;
    assert_eq!(
        capture_event_times(&sink.all(), &estate_tag),
        vec![instant, instant],
        "one capture event per drawer, all at the batch now; a row's capture date does not move them"
    );
}
