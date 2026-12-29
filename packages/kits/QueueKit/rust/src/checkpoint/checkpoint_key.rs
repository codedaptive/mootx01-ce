// checkpoint_key: the job-table id of a checkpoint's (id, stream) pair.

use crate::{JobId, StreamId};

// The queue envelope has a globally unique id, while this API identifies a
// checkpoint by (id, stream). Encode both without changing the queue schema.
// The length delimiter makes embedded punctuation unambiguous.
pub(super) fn checkpoint_key(id: &JobId, stream: &StreamId) -> String {
    format!("checkpoint:{}:{}:{}", stream.0.len(), stream.0, id.0)
}
