// matrix/refresh/matrix_refresh_worker/is_closed.rs — distinguishes worker
// retirement from a live worker's refresh failure.
use std::sync::atomic::Ordering;

use super::MatrixRefreshWorker;

impl MatrixRefreshWorker {
    /// Whether `close` has signalled cancellation, even if a pass is still running.
    pub(crate) fn is_closed(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
}
