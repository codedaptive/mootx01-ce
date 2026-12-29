use super::{DutyKind, RetrainBasisReason};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Queue the basis retrain on this estate for `reason`, single occupancy per estate. The
    /// reason is kept for the next retrain claim even when no job is sent; `VocabularyDrift`
    /// wins over `CensusDebt`. Returns whether a job was sent: `false` when the foreground gate
    /// is busy or a retrain is already queued. A stale handle fails with `EstateNotOpen`.
    pub fn enqueue_retrain_basis(&self, handle: &EstateHandle, reason: RetrainBasisReason, now_millis: i64)
        -> Result<bool, GeniusLocusKitError> {
        let kind = DutyKind::RetrainBasis;
        self.estate_for(handle)?;
        self.note_pending_retrain_reason(handle, reason);
        if self.foreground_gate.is_busy() || self.duty_queued.borrow().get(handle).is_some_and(|set| set.contains(&kind)) {
            return Ok(false);
        }
        self.send_duty_job(handle, kind, now_millis)
    }
}
