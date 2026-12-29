// codechi:test rit
// await_drain_snapshot.rs — the await-empty latch reads the outstanding count
// as ONE snapshot.
//
// A drainer that takes over the encode lease reclaims a dead claimant's jobs
// (`reclaim_in_flight_for_stream`: "cur" → "new" in one statement). If the
// latch read pending and in-flight as two separate queries and the reclaim
// landed between them, both read zero and the latch returned with every job
// still queued. The wrapper below forwards to a real PersistenceKitBackend and
// fires a real reclaim immediately after the latch's FIRST count read, which
// makes that interleaving deterministic. Nobody drains, so the correct outcome
// is `DrainTimeout` with all four jobs pending.
#![cfg(feature = "persistencekit")]

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::kit_job_support::make_backend;
use queuekit::backend::WatchHandler;
use queuekit::persistencekit::PersistenceKitBackend;
use queuekit::{
    ArtifactRef, HLC, Job, JobId, ObservationStatus, QueueBackend, QueueError, QueueKit,
    SessionId, StreamId,
};
use serde_json::Map;

fn encode() -> StreamId {
    StreamId("encode".to_string())
}

/// Forwards to `inner`; after the first count read of any kind it runs
/// `inner.reclaim_in_flight_for_stream("encode")` once.
struct ReclaimAfterFirstCount {
    inner: PersistenceKitBackend,
    fired: AtomicBool,
}

impl ReclaimAfterFirstCount {
    fn after_count_read(&self) {
        if !self.fired.swap(true, Ordering::SeqCst) {
            self.inner.reclaim_in_flight_for_stream(&encode()).unwrap();
        }
    }
}

impl QueueBackend for ReclaimAfterFirstCount {
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        self.inner.write(job)
    }
    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available(limit)
    }
    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        self.inner.drain_available_for_stream(stream, limit)
    }
    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        self.inner.complete(job_id, status, artifacts)
    }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.inner.in_flight()
    }
    fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.inner.completed(stream_id)
    }
    fn watch(&self, _handler: WatchHandler) -> Result<(), QueueError> {
        Ok(())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn pending_count(&self) -> Result<usize, QueueError> {
        let n = self.inner.pending_count()?;
        self.after_count_read();
        Ok(n)
    }
    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let n = self.inner.pending_count_for_stream(stream)?;
        self.after_count_read();
        Ok(n)
    }
    fn in_flight_count(&self) -> Result<usize, QueueError> {
        let n = self.inner.in_flight_count()?;
        self.after_count_read();
        Ok(n)
    }
    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let n = self.inner.in_flight_count_for_stream(stream)?;
        self.after_count_read();
        Ok(n)
    }
    fn outstanding_count(&self) -> Result<usize, QueueError> {
        let n = self.inner.outstanding_count()?;
        self.after_count_read();
        Ok(n)
    }
    fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let n = self.inner.outstanding_count_for_stream(stream)?;
        self.after_count_read();
        Ok(n)
    }
}

fn job(seq: u64, stream: &str) -> Job {
    Job {
        id: JobId(format!("snap-{:04}", seq)),
        stream_id: StreamId(stream.to_string()),
        submitted_at: HLC {
            physical_time: 1_700_000_000_000 + seq as i64,
            logical_count: 0,
            node_id: 1,
        },
        priority: 50,
        payload: format!("payload-{}", seq).into_bytes(),
        extensions: Map::new(),
    }
}

fn killed_claimant_queue(other_stream: bool) -> PersistenceKitBackend {
    let backend = make_backend();
    for i in 1..=4 {
        backend.write(&job(i, "encode")).unwrap();
    }
    let claimed = backend.drain_available_for_stream(&encode(), 100).unwrap();
    assert_eq!(claimed.len(), 4);
    if other_stream {
        backend.write(&job(5, "dreaming")).unwrap();
    }
    backend
}

fn wrapped(inner: PersistenceKitBackend) -> QueueKit<ReclaimAfterFirstCount> {
    QueueKit::new(ReclaimAfterFirstCount { inner, fired: AtomicBool::new(false) })
}

#[test]
fn stream_latch_does_not_return_when_a_reclaim_lands_between_reads() {
    let kit = wrapped(killed_claimant_queue(true));
    let result = kit.await_drain_for_stream(
        &encode(),
        Duration::from_millis(10),
        Duration::from_millis(300),
    );
    assert!(
        matches!(result, Err(QueueError::DrainTimeout { .. })),
        "the latch must not release with four jobs queued; got {result:?}"
    );
    let inner = &kit.backend().inner;
    assert_eq!(inner.pending_count_for_stream(&encode()).unwrap(), 4);
    assert_eq!(inner.in_flight_count_for_stream(&encode()).unwrap(), 0);
}

/// No other stream's pending job here: it would keep a two-read total above
/// zero, so the latch would hold even without the one-snapshot read.
#[test]
fn global_latch_does_not_return_when_a_reclaim_lands_between_reads() {
    let kit = wrapped(killed_claimant_queue(false));
    let result = kit.await_drain(Duration::from_millis(10), Duration::from_millis(300));
    assert!(
        matches!(result, Err(QueueError::DrainTimeout { .. })),
        "the latch must not release with four jobs queued; got {result:?}"
    );
    assert_eq!(kit.backend().inner.pending_count().unwrap(), 4);
}

/// The single-statement count agrees with the split counts on a quiescent
/// mixed queue, whole and per stream, and the facade routes to it.
#[test]
fn outstanding_count_is_pending_plus_in_flight() {
    let backend = killed_claimant_queue(true);
    backend.write(&job(6, "encode")).unwrap();
    let first = backend.in_flight().unwrap().into_iter().next().unwrap();
    backend.complete(&first.id, ObservationStatus::Done, vec![]).unwrap();
    // encode: 3 cur + 1 new (+1 done, not counted); dreaming: 1 new.
    assert_eq!(backend.outstanding_count_for_stream(&encode()).unwrap(), 4);
    assert_eq!(
        backend.outstanding_count_for_stream(&StreamId("dreaming".into())).unwrap(),
        1
    );
    assert_eq!(
        backend.outstanding_count_for_stream(&StreamId("unknown".into())).unwrap(),
        0
    );
    assert_eq!(backend.outstanding_count().unwrap(), 5);
    let kit = QueueKit::new(backend);
    assert_eq!(kit.outstanding_count_for_stream(&encode()).unwrap(), 4);
    assert_eq!(kit.outstanding_count().unwrap(), 5);
}
