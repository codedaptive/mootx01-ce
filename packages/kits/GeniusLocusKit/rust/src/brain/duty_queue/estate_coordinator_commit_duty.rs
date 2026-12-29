use super::{with_deferred_duty_checkpoints, DutyDrainReport, DutyRunOutput};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Commit a duty's run output under the coordinator: the commit half of `drain_duty`. A
    /// yielded run returns its jobs to the queue unpaid. Otherwise every claimed job is replied
    /// done and the debt recounted, re-enqueued while it remains; a batch error completes the
    /// jobs with concerns and is returned. A stale handle fails with `EstateNotOpen` and leaves
    /// the jobs in flight for the next mount's reclaim. The claim lease is released on return.
    pub fn commit_duty(&mut self, handle: &EstateHandle, output: DutyRunOutput, now_millis: i64) -> Result<DutyDrainReport, GeniusLocusKitError> {
        self.estate_for(handle)?;
        let (estate, queue, wal_pages) = self.duty_checkpoint_targets(handle);
        with_deferred_duty_checkpoints(estate.as_deref(), queue.as_ref(), wal_pages,
            || self.commit_duty_body(handle, output, now_millis))
    }
}
