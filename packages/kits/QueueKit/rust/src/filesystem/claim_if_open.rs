use super::FilesystemBackend;
use crate::error::QueueError;
use crate::job::{Job, SessionId, StreamId};

impl FilesystemBackend {
    pub(crate) fn claim_if_open(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        if self.claim_gate.as_ref().is_some_and(|gate| !gate.may_claim()) {
            return Ok(None);
        }
        match stream {
            Some(stream) => self.claim_stream_from_new(stream, limit),
            None => self.claim_all_from_new(limit),
        }
        .map(Some)
    }
}
