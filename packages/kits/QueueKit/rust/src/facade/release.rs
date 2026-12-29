use crate::backend::QueueBackend;
use crate::error::QueueError;
use crate::job::{JobId, SessionId};

use super::QueueKit;

impl<B: QueueBackend> QueueKit<B> {
    pub fn release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError> {
        self.backend.release(job_id, session)
    }
}
