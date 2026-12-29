// is_checkpoint: the stream and status fence on a returned job-table row.

use crate::StreamId;
use persistence_kit::TypedValue as V;

/// Whether a job-table row is a retained checkpoint of `stream`: the fence the keyed and prefix
/// reads apply to the rows their id lookup returns.
pub(super) fn is_checkpoint(row: &persistence_kit::StorageRow, stream: &StreamId) -> bool {
    matches!(row.get("stream_id"), Some(V::Text(s)) if *s == stream.0)
        && matches!(row.get("status"), Some(V::Text(s)) if s == "checkpoint")
}
