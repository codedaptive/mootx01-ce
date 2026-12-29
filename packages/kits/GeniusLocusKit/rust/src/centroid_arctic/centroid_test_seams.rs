// centroid_arctic/centroid_test_seams.rs — the container-centroid test seams.

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The checkpoint store the centroid fold reads and writes, so a test can snapshot and rewind
    /// the lane checkpoints.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn centroid_checkpoint_store_for_tests(&self, handle: &EstateHandle) -> Result<queuekit::QueueCheckpointStore, SignalReadError> {
        self.fact_checkpoints(handle).map_err(signal_underlying)
    }
    /// Checkpoint rows (lane rows and member rows) read by the container-centroid fold so far
    /// (test seam).
    #[cfg(any(test, feature = "test-seams"))]
    pub fn centroid_checkpoint_rows_read(&self) -> usize {
        self.centroid_rows_read.load(std::sync::atomic::Ordering::Relaxed)
    }
    /// Bytes of checkpoint rows the container-centroid fold has read and written so far, as
    /// `(read, written)` (test seam): a fold's bytes must not grow with the size of the containers
    /// it touches.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn centroid_checkpoint_bytes(&self) -> (usize, usize) {
        (self.centroid_bytes_read.load(std::sync::atomic::Ordering::Relaxed),
         self.centroid_bytes_written.load(std::sync::atomic::Ordering::Relaxed))
    }
    /// Treat the next `count` container-centroid commits as lost races (test seam): the commit is
    /// skipped and the fold returns `CentroidCommitLost`, exactly as when a concurrent fold changed
    /// a lane row first.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn force_centroid_commit_losses_for_tests(&self, count: usize) {
        self.centroid_commit_losses_for_tests.store(count, std::sync::atomic::Ordering::Relaxed);
    }
    /// Write each of `rivals`, in order, to the container-centroid refresh marker between the
    /// dirty write's read and its compare-and-swap, one per attempt (test seam): that swap then
    /// loses, exactly as when a span-encode drain (`Dirty`) or a settle (`Clean`) wrote first.
    /// Replaces any rivals not yet used.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn force_centroid_dirty_marker_rivals_for_tests(&self, rivals: &[crate::CentroidDirtyMarkerRival]) {
        let mut queue = self.centroid_dirty_marker_rivals_for_tests.lock().unwrap_or_else(|p| p.into_inner());
        *queue = rivals.iter().copied().collect();
    }
}
