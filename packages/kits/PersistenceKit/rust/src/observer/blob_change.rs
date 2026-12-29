//! BlobChange: one blob change notification.

use super::BlobEvent;

/// A single blob change notification.
///
/// `bytes` carries the payload for `Put` events (last-write-wins semantics
/// in the incremental dirty accumulator). For `Delete` events `bytes` is `None`.
#[derive(Debug, Clone)]
pub struct BlobChange {
    pub key: String,
    pub event: BlobEvent,
    /// Payload on `Put`; `None` on `Delete`.
    pub bytes: Option<Vec<u8>>,
}
