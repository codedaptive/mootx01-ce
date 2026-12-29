// brain/duty_queue/estate_coordinator_claim_duty_jobs.rs — the coordinator's
// claim and completion of duty jobs run outside the coordinator lock.

use super::DutyKind;
use crate::brain::duty_claim_lease::DutyClaimLease;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Claim the jobs on `kind`'s stream without running them, for a caller
    /// that must run the batch body outside the coordinator lock (the
    /// dreaming theta retrain, which would otherwise hold every verb for the
    /// length of a retrain). Pair with `complete_duty_job`.
    ///
    /// The claim is made under the duty's claim lease, kept until the last claimed job is
    /// completed; an empty claim releases it at once. While another live process holds the
    /// lease nothing is claimed. A handle that is not open fails with
    /// `EstateNotOpen` before any lease is taken or queue mounted. A claimed
    /// `RetrainBasis` job clears the estate's pending retrain reason.
    pub fn claim_duty_jobs(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<Vec<queuekit::JobId>, GeniusLocusKitError> {
        self.estate_for(handle)?;
        let lease = self.take_duty_claim_lease(handle, kind);
        if matches!(lease, DutyClaimLease::HeldElsewhere) {
            return Ok(Vec::new());
        }
        self.ensure_dreaming_queue(handle);
        let map = self.dreaming_queues.borrow();
        let Some((queue, _)) = map.get(handle) else {
            return Err(Self::duty_failure(kind, "queue entry missing after ensure_dreaming_queue".to_string()));
        };
        let batch = queue
            .drain_for_stream(
                    &kind.stream_id(),
                    queuekit::DEFAULT_CLAIM_BATCH_LIMIT,
                    now_millis as f64 / 1000.0,
                )
            .map_err(|e| Self::duty_failure(kind, format!("drain: {e}")))?;
        drop(map);
        if let Some(set) = self.duty_queued.borrow_mut().get_mut(handle) {
            set.remove(&kind);
        }
        let ids: Vec<queuekit::JobId> = batch.into_iter().map(|(job, _)| job.id).collect();
        if kind == DutyKind::RetrainBasis && !ids.is_empty() {
            self.pending_retrain_reasons.borrow_mut().remove(handle);
        }
        if let DutyClaimLease::Held(lease) = lease {
            self.keep_duty_claim_lease(handle, &ids, lease);
        }
        Ok(ids)
    }

    /// Complete a job claimed through `claim_duty_jobs`; the last completed
    /// job of a claim releases its claim lease.
    pub fn complete_duty_job(&self, handle: &EstateHandle, job_id: &queuekit::JobId, succeeded: bool) {
        let status = if succeeded { queuekit::ObservationStatus::Done } else { queuekit::ObservationStatus::DoneWithConcerns };
        self.reply_duty(handle, job_id, status);
        self.release_duty_claim_lease(handle, job_id);
    }

    pub(super) fn reply_duty(&self, handle: &EstateHandle, job_id: &queuekit::JobId, status: queuekit::ObservationStatus) {
        let map = self.dreaming_queues.borrow();
        if let Some((queue, _)) = map.get(handle) {
            if let Err(e) = queue.reply(job_id, status, Vec::new()) {
                eprintln!("mootx01 duty: reply failed for {:?}: {e:?}", job_id);
            }
        }
    }
}
