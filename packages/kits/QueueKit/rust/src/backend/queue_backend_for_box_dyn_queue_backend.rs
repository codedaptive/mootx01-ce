// impl QueueBackend for Box<dyn QueueBackend>: the blanket forwarding impl for a boxed backend.

use std::any::Any;
use std::time::Duration;

use crate::error::QueueError;
use crate::job::{ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId, HLC};

use super::{QueueBackend, WatchHandler};

/// Blanket forwarding impl so a boxed backend is itself a `QueueBackend`. This is
/// what lets the `QueueKit<B>` facade be parameterised as
/// `QueueKit<Box<dyn QueueBackend>>` and hold either concrete backend behind one
/// type. `as_any` forwards to the inner concrete backend (not the box) so the
/// facade's downcast resolves to `PersistenceKitBackend`, not `Box<…>`.
///
/// Every method is forwarded, the defaulted ones included. A defaulted method
/// left out here would run the trait default on the box rather than the inner
/// backend's override, so a boxed backend would lose its own `write_batch`,
/// `complete_batch`, count probes, newest-stamp read and await latches while still returning
/// correct results. `rust/tests/boxed_forwarding.rs` pins this.
impl QueueBackend for Box<dyn QueueBackend> {
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        (**self).write(job)
    }
    fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
        (**self).write_batch(jobs)
    }
    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        (**self).drain_available(limit)
    }
    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        (**self).complete(job_id, status, artifacts)
    }
    fn complete_batch(
        &self,
        completions: &[(JobId, ObservationStatus)],
    ) -> Result<usize, QueueError> {
        (**self).complete_batch(completions)
    }
    fn release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError> {
        (**self).release(job_id, session)
    }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        (**self).in_flight()
    }
    fn in_flight_count(&self) -> Result<usize, QueueError> {
        (**self).in_flight_count()
    }
    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        (**self).in_flight_count_for_stream(stream)
    }
    fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        (**self).completed(stream_id)
    }
    fn purge_completed(
        &self,
        stream: &StreamId,
        submitted_before_ms: i64,
        limit: usize,
    ) -> Result<usize, QueueError> {
        (**self).purge_completed(stream, submitted_before_ms, limit)
    }
    fn pending_count(&self) -> Result<usize, QueueError> {
        (**self).pending_count()
    }
    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        (**self).drain_available_for_stream(stream, limit)
    }
    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        (**self).pending_count_for_stream(stream)
    }
    fn newest_submitted_at(&self, stream: &StreamId) -> Result<Option<HLC>, QueueError> {
        (**self).newest_submitted_at(stream)
    }
    fn outstanding_count(&self) -> Result<usize, QueueError> {
        (**self).outstanding_count()
    }
    fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        (**self).outstanding_count_for_stream(stream)
    }
    fn await_drain(&self, poll_interval: Duration, timeout: Duration) -> Result<(), QueueError> {
        (**self).await_drain(poll_interval, timeout)
    }
    fn await_drain_for_stream(
        &self,
        stream: &StreamId,
        poll_interval: Duration,
        timeout: Duration,
    ) -> Result<(), QueueError> {
        (**self).await_drain_for_stream(stream, poll_interval, timeout)
    }
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        (**self).watch(handler)
    }
    fn claim_pass(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        (**self).claim_pass(stream, limit)
    }
    fn as_any(&self) -> &dyn Any {
        (**self).as_any()
    }
}
