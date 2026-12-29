use queuekit::backend::WatchHandler;
use queuekit::{ArtifactRef, Job, JobId, ObservationStatus, QueueBackend, QueueError, SessionId, StreamId};
use std::any::Any;

pub(crate) struct RefusingQueueBackend;

impl QueueBackend for RefusingQueueBackend {
    fn write(&self, _: &Job) -> Result<(), QueueError> { Err(QueueError::WriteFailed("write refused".into())) }
    fn drain_available(&self, _: usize) -> Result<Vec<(Job, SessionId)>, QueueError> { Ok(vec![]) }
    fn drain_available_for_stream(&self, _: &StreamId, _: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(vec![])
    }
    fn complete(&self, _: &JobId, _: ObservationStatus, _: Vec<ArtifactRef>) -> Result<(), QueueError> { Ok(()) }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError> { Ok(vec![]) }
    fn completed(&self, _: Option<&StreamId>) -> Result<Vec<Job>, QueueError> { Ok(vec![]) }
    fn pending_count(&self) -> Result<usize, QueueError> { Ok(0) }
    fn watch(&self, _: WatchHandler) -> Result<(), QueueError> { Ok(()) }
    fn as_any(&self) -> &dyn Any { self }
}
