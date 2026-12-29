//! `EstateCoordinator::reclaim_stale_duty_jobs`: Reclaim stale in-flight ("cur") duty jobs on every
//! duty stream whose claim lease (`duty-claim-<duty>`) this process can take: its claimer is gone,
//! so each such job is an orphan; reset to "new", the next settle pass pays it.

use super::*;

impl EstateCoordinator {
    /// Reclaim stale in-flight ("cur") duty jobs on every duty stream whose
    /// claim lease (`duty-claim-<duty>`) this process can take: its claimer is
    /// gone, so each such job is an orphan; reset to "new", the next settle
    /// pass pays it. A stream whose lease a live process holds is left alone.
    /// For the `mootx01 drain` finisher. The first mount of the durable queue
    /// already reclaims the same way, so a call that mounts it returns what is
    /// left after that. Returns the count reclaimed. A stale handle (closed or
    /// never opened) fails with `EstateNotOpen` and mounts no queue.
    pub fn reclaim_stale_duty_jobs(&self, handle: &EstateHandle) -> Result<usize, GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.ensure_dreaming_queue(handle);
        Ok(self.reclaim_unheld_duty_streams(handle))
    }
}
