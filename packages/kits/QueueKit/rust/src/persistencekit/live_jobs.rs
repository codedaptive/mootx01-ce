use super::PersistenceKitBackend;
use crate::error::QueueError;
use crate::job::{Job, StreamId};

impl PersistenceKitBackend {
    pub fn live_jobs(&self, stream: &StreamId) -> Result<Vec<Job>, QueueError> {
        self.list_jobs(&["new", "cur"], Some(stream))
    }
}
