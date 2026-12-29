// `SIGNAL_STREAM_ID`: the stream identifier of standing-signal jobs on the
// shared queue.

use queuekit::StreamId;

/// The canonical stream identifier for standing-signal jobs (recall-driven dreaming
/// Decision 7). Every `Job` sent to the shared `queue.sqlite` carries
/// `stream_id = SIGNAL_STREAM_ID`; the drain loop uses `drain_for_stream` to
/// claim only these jobs, leaving encode jobs or dreaming jobs on the same
/// queue.sqlite untouched.
pub const SIGNAL_STREAM_ID: &str = "signals";

pub(super) fn signal_stream_id() -> StreamId {
    StreamId(SIGNAL_STREAM_ID.to_string())
}
