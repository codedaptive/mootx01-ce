//! `EstateCoordinator::inject_recall_trace_ack_loss`: Lose the acks of the next committed
//! recall-trace transaction.

use super::*;

impl EstateCoordinator {
    /// The next recall-trace transaction that commits leaves its jobs queued
    /// (released at the end of the pass) instead of replying Done, as a
    /// process stopped between commit and ack would. Single use.
    ///
    /// Available when `test` or `feature = "test-seams"` is active.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn inject_recall_trace_ack_loss(&self) {
        self.test_force_recall_trace_ack_loss.set(true);
    }
}
