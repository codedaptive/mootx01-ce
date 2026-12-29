// QueueCheckpointWrite: one write of an atomic commit.

use crate::{JobId, StreamId};

use super::CheckpointPrecondition;

/// One write of an atomic `QueueCheckpointStore::commit`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueCheckpointWrite {
    pub id: JobId,
    pub stream: StreamId,
    pub precondition: CheckpointPrecondition,
    /// The row's new payload; `None` deletes the row.
    pub payload: Option<Vec<u8>>,
}
