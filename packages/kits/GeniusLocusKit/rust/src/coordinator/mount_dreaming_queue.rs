//! `EstateCoordinator::mount_dreaming_queue`: Force-mount the dreaming queue for `handle` so that
//! `dreaming_queue_pending_count_for_gate` returns a real count rather than `None` on a fresh open.

use super::*;

impl EstateCoordinator {
    /// Force-mount the dreaming queue for `handle` so that
    /// `dreaming_queue_pending_count_for_gate` returns a real count rather than
    /// `None` on a fresh open.
    ///
    /// On a non-frozen handle, a qualifying external-origin recall can mount the
    /// queue via `enqueue_dreaming_item`. This method mounts it eagerly so the
    /// `mootx01 dream` command can probe a non-frozen SQLite estate's persistent
    /// `queue.sqlite` backlog before any recall fires. Frozen handles mount a
    /// transient queue for the handle without opening the sibling. Idempotent:
    /// a second call returns immediately when the queue is already mounted.
    ///
    /// On SQLite mount failure, falls back to a transient in-memory backend —
    /// the same degradation path as `enqueue_dreaming_item`. A stale handle
    /// (closed or never opened) is a no-op: nothing is mounted and nothing is
    /// reported, since the call returns `()`.
    pub fn mount_dreaming_queue(&self, handle: &EstateHandle) {
        self.ensure_dreaming_queue(handle);
    }
}
