use super::{with_deferred_duty_checkpoints, DutyClaim, DutyDrainReport, DutyKind, DutyRetrainOutcome};
use crate::brain::duty_claim_lease::DutyClaimLease;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Claim `kind`'s queued jobs and prepare their model phase, under the coordinator: the claim
    /// half of `drain_duty`. A stale handle fails with `EstateNotOpen` before any lease or queue
    /// is taken. A claim that `duty_entry_stand_down` stands down settles before the lease and
    /// the claim with its report; a claim lease another live process holds settles with
    /// `lease_held`; an empty claim settles as a drain that ran nothing. Claimed jobs come back as
    /// `DutyClaim::Work`, holding the claim lease until their output is committed or dropped.
    pub fn claim_duty(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<DutyClaim, GeniusLocusKitError> {
        self.estate_for(handle)?;
        if let Some(report) = self.duty_entry_stand_down(handle, kind, now_millis)? {
            return Ok(DutyClaim::Settled(report));
        }
        let lease = match self.take_duty_claim_lease(handle, kind) {
            DutyClaimLease::HeldElsewhere => return Ok(DutyClaim::Settled(DutyDrainReport { kind, jobs_run: 0, units_paid: 0,
                refused: 0, skipped_inadmissible: 0, remaining_debt: self.duty_debt_at(handle, kind, now_millis)?, made_progress: false, lease_held: true,
                retrain_outcome: DutyRetrainOutcome::NoRetrainRan })),
            DutyClaimLease::Held(lease) => Some(lease),
            DutyClaimLease::Unavailable => None,
        };
        let (estate, queue, wal_pages) = self.duty_checkpoint_targets(handle);
        with_deferred_duty_checkpoints(estate.as_deref(), queue.as_ref(), wal_pages,
            || self.claim_duty_body(handle, kind, lease, now_millis))
    }
}
