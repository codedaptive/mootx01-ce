//! `EstateCoordinator::dreaming_queue_is_mounted`: Returns `true` if a dreaming queue has been
//! mounted for `handle`.

use super::*;

impl EstateCoordinator {
    // ── Dreaming queue inspection seams (test-only) ──────────────────────────
    //
    // Integration tests verify that `recall_scored` with `External` origin
    // mounts and populates the dreaming queue. The queue itself is private
    // state managed by `ensure_dreaming_queue` and `enqueue_dreaming_item`;
    // these accessors expose only the observable properties tests need.
    // They follow the same `#[cfg(any(test, ...))]` pattern as the
    // `inject_*` seams.

    /// Returns `true` if a dreaming queue has been mounted for `handle`.
    ///
    /// Tests use this to confirm that `recall_scored` with an `Internal` origin
    /// does NOT mount the queue (B-10a guard).
    #[cfg(any(test, feature = "test-seams"))]
    pub fn dreaming_queue_is_mounted(&self, handle: &EstateHandle) -> bool {
        self.dreaming_queues.borrow().contains_key(handle)
    }
}
