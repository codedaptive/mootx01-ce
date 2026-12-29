// drain_await_error.rs: `drain_await_error`, the mapping of a queue drain-await
// error to a CorpusKit error.

use super::*;

/// Preserve drain-timeout depths without classifying a busy drain as unavailable.
pub(crate) fn drain_await_error(error: QueueError, context: &str) -> CorpusKitError {
    match error {
        QueueError::DrainTimeout { pending, in_flight } => {
            CorpusKitError::DrainTimeout { pending, in_flight }
        }
        other => CorpusKitError::StoreUnavailable(format!("{context}: {other:?}")),
    }
}
