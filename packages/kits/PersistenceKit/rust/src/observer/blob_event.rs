//! BlobEvent: the blob mutation kinds.

/// Type of blob mutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlobEvent {
    Put,
    Delete,
}
