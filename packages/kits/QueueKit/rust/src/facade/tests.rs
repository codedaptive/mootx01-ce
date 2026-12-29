// codechi:test zut
use super::{QueueKit, QueueLatencyWindow, EMISSION_INTERVAL_S};
use crate::backend::{QueueBackend, WatchHandler};
use crate::error::QueueError;
use crate::job::{ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId};
use std::any::Any;

mod telemetry_capture;
use telemetry_capture::{captured_from, emission_times};

/// An empty backend: `drain_available` claims nothing and `pending_count`
/// reads zero, which is all `drain` and `report_drain_stats` touch.
struct EmptyBackend;

impl QueueBackend for EmptyBackend {
    fn write(&self, _job: &Job) -> Result<(), QueueError> { Ok(()) }
    fn drain_available(&self, _limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(Vec::new())
    }
    fn complete(&self, _id: &JobId, _s: ObservationStatus, _a: Vec<ArtifactRef>) -> Result<(), QueueError> {
        Ok(())
    }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError> { Ok(Vec::new()) }
    fn completed(&self, _stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        Ok(Vec::new())
    }
    fn pending_count(&self) -> Result<usize, QueueError> { Ok(0) }
    fn drain_available_for_stream(
        &self,
        _stream: &StreamId,
        _limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(Vec::new())
    }
    fn watch(&self, _handler: WatchHandler) -> Result<(), QueueError> { Ok(()) }
    fn as_any(&self) -> &dyn Any { self }
}

/// Install a capturing sink, enable Intellectus, run `body` against a
/// facade tagged `tag`, then restore the no-op sink and disabled gate.
/// Returns the metric samples this facade emitted, as `(name, value, ts)`.
fn captured(tag: &str, body: impl FnOnce(&QueueKit<EmptyBackend>)) -> Vec<(String, f64, f64)> {
    captured_from(tag, QueueKit::new(EmptyBackend), body)
}

#[test]
fn throttle_n_ticks_within_interval_emit_once() {
    // Ticks at t=1000..1009 (1 s apart) through the public `drain`. The
    // first tick fires (last emission starts at 0); the rest fall inside
    // the 30 s interval.
    let samples = captured("throttle-n-ticks", |kit| {
        for i in 0..10 {
            kit.drain(16, 1000.0 + i as f64).unwrap();
        }
    });
    assert_eq!(emission_times(&samples), vec![1000.0],
        "10 drains within the 30s interval must emit exactly once, on the first");
}

#[test]
fn throttle_boundary_fires_second_emission() {
    // t=1000 fires; t=1029.9 is 29.9 s on (inside); t=1030.1 is 30.1 s on.
    let samples = captured("throttle-boundary", |kit| {
        for now in [1000.0, 1029.9, 1030.1] {
            kit.report_drain_stats(&[], 5.0, now);
        }
    });
    assert_eq!(emission_times(&samples), vec![1000.0, 1030.1],
        "t=1029.9 is inside the interval; t=1030.1 crosses it");
    assert!(1030.1 - 1000.0 >= EMISSION_INTERVAL_S);
}

#[test]
fn throttle_window_accumulates_on_non_emitting_ticks() {
    // One 100 ms tick that emits, ten 0 ms ticks that do not, then a 0 ms
    // tick past the interval. The second emission's p50 must reflect the
    // ten silent ticks, so the window accumulated while emission was held.
    let samples = captured("throttle-window", |kit| {
        kit.report_drain_stats(&[], 100.0, 1000.0);
        for i in 1..=10 {
            kit.report_drain_stats(&[], 0.0, 1000.0 + i as f64);
        }
        kit.report_drain_stats(&[], 0.0, 1031.0);
    });
    let p50: Vec<(f64, f64)> = samples
        .iter()
        .filter(|(name, _, _)| name == "queue.latency_p50_ms")
        .map(|(_, v, ts)| (*ts, *v))
        .collect();
    assert_eq!(p50.len(), 2, "two emissions expected, got {p50:?}");
    assert_eq!(p50[0], (1000.0, 100.0), "the first emission sees only the 100 ms tick");
    assert_eq!(p50[1].0, 1031.0, "the second emission fires at t=1031");
    assert!(p50[1].1 < 100.0,
        "p50 must reflect the 10 accumulated 0 ms ticks; expected < 100, got {}", p50[1].1);
}

// NaN, infinity, and out-of-range p must return 0.0 before the float-to-index cast.
#[test]
fn percentile_nan_and_infinity_return_zero() {
    let mut w = QueueLatencyWindow::new(100);
    w.append(10.0);
    w.append(20.0);

    // Non-finite inputs.
    assert_eq!(w.percentile(f64::NAN), 0.0, "percentile(NaN) must return 0");
    assert_eq!(w.percentile(f64::INFINITY), 0.0, "percentile(+inf) must return 0");
    assert_eq!(w.percentile(f64::NEG_INFINITY), 0.0, "percentile(-inf) must return 0");

    // Out-of-range inputs.
    assert_eq!(w.percentile(-1.0), 0.0, "percentile(-1) must return 0");
    assert_eq!(w.percentile(101.0), 0.0, "percentile(101) must return 0");

    // Boundary values must still work correctly.
    assert_eq!(w.percentile(0.0), 10.0, "percentile(0) must return the minimum sample");
    assert_eq!(w.percentile(100.0), 20.0, "percentile(100) must return the maximum sample");
}

#[test]
fn percentile_empty_window_returns_zero_regardless_of_p() {
    let w = QueueLatencyWindow::new(100);
    assert_eq!(w.percentile(50.0), 0.0);
    assert_eq!(w.percentile(f64::NAN), 0.0);
}
