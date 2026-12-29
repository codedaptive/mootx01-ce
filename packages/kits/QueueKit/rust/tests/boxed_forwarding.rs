// codechi:test rit
// `impl QueueBackend for Box<dyn QueueBackend>` must forward EVERY trait method,
// including the ones that carry a default body.
//
// A defaulted method the box does not forward silently runs the trait default
// on the box instead of the concrete backend's override: a boxed
// FilesystemBackend would lose its single-fsync `write_batch` and its one-scan
// `complete_batch`, and PersistenceKitBackend its one-snapshot
// `outstanding_count`. The result is still correct, just slow, so no
// behavioural test of a real backend notices.
//
// The spy below overrides every defaulted method and records which ones ran.
// Each test calls one method through `Box<dyn QueueBackend>` and asserts the
// spy's override ran, not the trait default (which would instead reach the
// spy's required methods and record THOSE names).

use std::any::Any;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, Job, JobId, ObservationStatus, QueueBackend, QueueError, SessionId, StreamId, HLC};

/// Records the name of every method that runs on it. Required methods record
/// too, so a test can see the trait default reaching them instead of the
/// override.
struct SpyBackend {
    calls: Arc<Mutex<Vec<&'static str>>>,
}

impl SpyBackend {
    fn record(&self, name: &'static str) {
        self.calls.lock().unwrap().push(name);
    }
}

impl QueueBackend for SpyBackend {
    fn write(&self, _job: &Job) -> Result<(), QueueError> {
        self.record("write");
        Ok(())
    }
    fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
        self.record("write_batch");
        Ok(jobs.len())
    }
    fn drain_available(&self, _limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.record("drain_available");
        Ok(Vec::new())
    }
    fn complete(
        &self,
        _job_id: &JobId,
        _status: ObservationStatus,
        _artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        self.record("complete");
        Ok(())
    }
    fn complete_batch(
        &self,
        completions: &[(JobId, ObservationStatus)],
    ) -> Result<usize, QueueError> {
        self.record("complete_batch");
        Ok(completions.len())
    }
    fn release(&self, _job_id: &JobId, _session: &SessionId) -> Result<(), QueueError> {
        self.record("release");
        Ok(())
    }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.record("in_flight");
        Ok(Vec::new())
    }
    fn in_flight_count(&self) -> Result<usize, QueueError> {
        self.record("in_flight_count");
        Ok(0)
    }
    fn in_flight_count_for_stream(&self, _stream: &StreamId) -> Result<usize, QueueError> {
        self.record("in_flight_count_for_stream");
        Ok(0)
    }
    fn completed(&self, _stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.record("completed");
        Ok(Vec::new())
    }
    fn pending_count(&self) -> Result<usize, QueueError> {
        self.record("pending_count");
        Ok(0)
    }
    fn drain_available_for_stream(
        &self,
        _stream: &StreamId,
        _limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.record("drain_available_for_stream");
        Ok(Vec::new())
    }
    fn pending_count_for_stream(&self, _stream: &StreamId) -> Result<usize, QueueError> {
        self.record("pending_count_for_stream");
        Ok(0)
    }
    fn outstanding_count(&self) -> Result<usize, QueueError> {
        self.record("outstanding_count");
        Ok(0)
    }
    fn outstanding_count_for_stream(&self, _stream: &StreamId) -> Result<usize, QueueError> {
        self.record("outstanding_count_for_stream");
        Ok(0)
    }
    fn await_drain(&self, _poll_interval: Duration, _timeout: Duration) -> Result<(), QueueError> {
        self.record("await_drain");
        Ok(())
    }
    fn await_drain_for_stream(
        &self,
        _stream: &StreamId,
        _poll_interval: Duration,
        _timeout: Duration,
    ) -> Result<(), QueueError> {
        self.record("await_drain_for_stream");
        Ok(())
    }
    fn watch(&self, _handler: WatchHandler) -> Result<(), QueueError> {
        self.record("watch");
        Ok(())
    }
    fn purge_completed(
        &self,
        _stream: &StreamId,
        _submitted_before_ms: i64,
        _limit: usize,
    ) -> Result<usize, QueueError> {
        self.record("purge_completed");
        Ok(0)
    }
    fn newest_submitted_at(&self, _stream: &StreamId) -> Result<Option<HLC>, QueueError> {
        self.record("newest_submitted_at");
        Ok(None)
    }
    fn claim_pass(
        &self,
        _stream: Option<&StreamId>,
        _limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        self.record("claim_pass");
        Ok(None)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A boxed spy plus the shared call log.
fn boxed_spy() -> (Box<dyn QueueBackend>, Arc<Mutex<Vec<&'static str>>>) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let spy: Box<dyn QueueBackend> = Box::new(SpyBackend { calls: Arc::clone(&calls) });
    (spy, calls)
}

/// Call `f` on the box through the `QueueBackend` impl for
/// `Box<dyn QueueBackend>` itself (not by auto-deref to the inner value), then
/// return the methods that ran on the spy.
fn calls_through_box(f: impl FnOnce(&Box<dyn QueueBackend>)) -> Vec<&'static str> {
    let (boxed, calls) = boxed_spy();
    f(&boxed);
    let log = calls.lock().unwrap().clone();
    log
}

/// Static dispatch on the `Box` impl: `B` is `Box<dyn QueueBackend>`, so the
/// call resolves to the box's own forwarding body, exactly as it does inside
/// `QueueKit<Box<dyn QueueBackend>>`.
fn via<B: QueueBackend, R>(b: &B, f: impl FnOnce(&B) -> R) -> R {
    f(b)
}

#[test]
fn boxed_write_batch_runs_the_backend_override() {
    // An empty slice: the trait default would run zero `write`s and record
    // nothing, so only the override can put `write_batch` in the log.
    let log = calls_through_box(|b| {
        assert_eq!(via(b, |b| b.write_batch(&[])).unwrap(), 0);
    });
    assert_eq!(log, vec!["write_batch"], "boxed write_batch must reach the override");
}

#[test]
fn boxed_complete_batch_runs_the_backend_override() {
    let log = calls_through_box(|b| {
        let completions = vec![(JobId("j1".into()), ObservationStatus::Done)];
        assert_eq!(via(b, |b| b.complete_batch(&completions)).unwrap(), 1);
    });
    assert_eq!(log, vec!["complete_batch"], "boxed complete_batch must reach the override, not loop complete");
}

#[test]
fn boxed_in_flight_counts_run_the_backend_overrides() {
    let s = StreamId("s".into());
    let log = calls_through_box(|b| {
        via(b, |b| b.in_flight_count()).unwrap();
        via(b, |b| b.in_flight_count_for_stream(&s)).unwrap();
    });
    assert_eq!(log, vec!["in_flight_count", "in_flight_count_for_stream"]);
}

#[test]
fn boxed_pending_and_outstanding_counts_run_the_backend_overrides() {
    let s = StreamId("s".into());
    let log = calls_through_box(|b| {
        via(b, |b| b.pending_count_for_stream(&s)).unwrap();
        via(b, |b| b.outstanding_count()).unwrap();
        via(b, |b| b.outstanding_count_for_stream(&s)).unwrap();
    });
    assert_eq!(
        log,
        vec!["pending_count_for_stream", "outstanding_count", "outstanding_count_for_stream"]
    );
}

#[test]
fn boxed_await_drain_runs_the_backend_override() {
    // The trait default would poll `outstanding_count` instead.
    let log = calls_through_box(|b| {
        via(b, |b| b.await_drain(Duration::from_millis(1), Duration::from_millis(10))).unwrap();
    });
    assert_eq!(log, vec!["await_drain"], "boxed await_drain must reach the override");
}

#[test]
fn boxed_await_drain_for_stream_runs_the_backend_override() {
    let s = StreamId("s".into());
    let log = calls_through_box(|b| {
        via(b, |b| {
            b.await_drain_for_stream(&s, Duration::from_millis(1), Duration::from_millis(10))
        })
        .unwrap();
    });
    assert_eq!(log, vec!["await_drain_for_stream"], "boxed await_drain_for_stream must reach the override");
}

#[test]
fn boxed_purge_completed_runs_the_backend_override() {
    // The trait default returns Ok(0) without touching the spy, so only the
    // override can put `purge_completed` in the log (SPEC B-10).
    let s = StreamId("s".into());
    let log = calls_through_box(|b| {
        assert_eq!(via(b, |b| b.purge_completed(&s, 0, 1)).unwrap(), 0);
    });
    assert_eq!(log, vec!["purge_completed"], "boxed purge_completed must reach the override");
}

#[test]
fn boxed_newest_submitted_at_runs_the_backend_override() {
    // The trait default returns BackendUnavailable without touching the spy, so
    // only the override can put `newest_submitted_at` in the log.
    let s = StreamId("s".into());
    let log = calls_through_box(|b| {
        assert_eq!(via(b, |b| b.newest_submitted_at(&s)).unwrap(), None);
    });
    assert_eq!(log, vec!["newest_submitted_at"], "boxed newest_submitted_at must reach the override");
}

#[test]
fn boxed_release_runs_the_backend_override() {
    let log = calls_through_box(|b| {
        via(b, |b| b.release(&JobId("j1".into()), &SessionId("s1".into()))).unwrap();
    });
    assert_eq!(log, vec!["release"], "boxed release must reach the override, not the unsupported default");
}

#[test]
fn boxed_claim_pass_runs_the_backend_override() {
    let s = StreamId("s".into());
    let log = calls_through_box(|b| {
        assert_eq!(via(b, |b| b.claim_pass(None, 1)).unwrap().map(|v| v.len()), None);
        assert_eq!(via(b, |b| b.claim_pass(Some(&s), 1)).unwrap().map(|v| v.len()), None);
    });
    assert_eq!(log, vec!["claim_pass", "claim_pass"], "boxed claim_pass must reach the override, not the plain drain");
}
