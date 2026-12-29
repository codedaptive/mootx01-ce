//! `EstateCoordinator::inject_recall_trace_enqueue_error`: Make the next recall-trace job enqueue
//! fail.

use super::*;

impl EstateCoordinator {
    /// Make the next `enqueue_recall_trace_job` fail with `msg`, so the recall
    /// reports `recall.trace_write_failed`. Single use: later enqueues behave
    /// normally.
    ///
    /// Available when `test` or `feature = "test-seams"` is active.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn inject_recall_trace_enqueue_error(&self, msg: impl Into<String>) {
        *self.test_force_recall_trace_enqueue_error.borrow_mut() = Some(msg.into());
    }
}
