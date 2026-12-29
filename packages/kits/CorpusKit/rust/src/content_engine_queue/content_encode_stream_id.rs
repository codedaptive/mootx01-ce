// content_encode_stream_id.rs: `content_encode_stream_id`, the encode stream id.

use super::*;

/// The encode stream id, shared with the legacy pipeline, so one estate has
/// one encode drainer.
pub fn content_encode_stream_id() -> StreamId {
    StreamId("encode".to_string())
}
