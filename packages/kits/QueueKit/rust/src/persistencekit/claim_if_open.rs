use super::PersistenceKitBackend;
use crate::error::QueueError;
use crate::job::{Job, SessionId, StreamId};

impl PersistenceKitBackend {
    pub(crate) fn claim_if_open(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        if self.claim_gate.as_ref().is_some_and(|gate| !gate.may_claim()) {
            return Ok(None);
        }
        self.claim(stream, limit).map(Some)
    }
}
