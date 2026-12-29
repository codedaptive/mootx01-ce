//! `EstateCoordinator::set_duty_checkpoint_wal_pages`: Lower the WAL bound duty batches defer
//! checkpoints to (default `DUTY_CHECKPOINT_WAL_PAGES`), a test seam: a small estate's finisher
//! crosses a small bound, so a test can watch the log stay within it.

use super::*;

impl EstateCoordinator {
    /// Lower the WAL bound duty batches defer checkpoints to (default `DUTY_CHECKPOINT_WAL_PAGES`),
    /// a test seam: a small estate's finisher crosses a small bound, so a test can watch the log
    /// stay within it.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_duty_checkpoint_wal_pages(&self, pages: i64) { self.duty_checkpoint_wal_pages.set(pages); }
}
