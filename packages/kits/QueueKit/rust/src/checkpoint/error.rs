// error: a storage error as QueueError::BackendUnavailable.

use crate::QueueError;

pub(super) fn error(e: impl std::fmt::Debug) -> QueueError {
    QueueError::BackendUnavailable(format!("{e:?}"))
}
