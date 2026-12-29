// storage_err: a StorageError as QueueError::BackendUnavailable.

use persistence_kit::StorageError;

use crate::error::QueueError;

/// Map a StorageError to a QueueError. Used at backend boundaries.
pub(super) fn storage_err(e: StorageError) -> QueueError {
    QueueError::BackendUnavailable(e.to_string())
}
