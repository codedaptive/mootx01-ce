use super::{DutyClaim, DutyDrainReport, DutyKind, DutyPaid, DutyRetrainOutcome, DutyWork};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn claim_duty_body(&mut self, handle: &EstateHandle, kind: DutyKind, lease: Option<queuekit::QueueCheckpointLease>,
        now_millis: i64) -> Result<DutyClaim, GeniusLocusKitError> {
        let extraction = if kind == DutyKind::FactExtraction {
            let prepared = self.prepare_fact_extraction_batch(handle, self.duty_limits(handle).fact_extraction_batch, now_millis)?;
            if prepared.is_none() {
                let remaining_debt = self.duty_debt_at(handle, kind, now_millis)?;
                let lease_held = remaining_debt > 0 && self.fact_extraction_lease_held_elsewhere(handle);
                return Ok(DutyClaim::Settled(DutyDrainReport { kind, jobs_run: 0, units_paid: 0,
                    refused: 0, skipped_inadmissible: 0, remaining_debt, made_progress: false, lease_held,
                    retrain_outcome: DutyRetrainOutcome::NoRetrainRan }));
            }
            prepared
        } else { None };
        self.ensure_dreaming_queue(handle);
        let batch = {
            let map = self.dreaming_queues.borrow();
            let Some((queue, _)) = map.get(handle) else {
                return Err(Self::duty_failure(kind, "queue entry missing after ensure_dreaming_queue".to_string()));
            };
            queue
                .drain_for_stream(&kind.stream_id(), queuekit::DEFAULT_CLAIM_BATCH_LIMIT, now_millis as f64 / 1000.0)
                .map_err(|e| Self::duty_failure(kind, format!("drain: {e}")))?
        };
        if let Some(set) = self.duty_queued.borrow_mut().get_mut(handle) {
            set.remove(&kind);
        }
        if let Some(census) = self.duty_census.borrow_mut().get_mut(handle) {
            census.queued_at_millis.remove(&kind);
        }
        if batch.is_empty() {
            return self.settle_duty_drain(handle, kind, 0, DutyPaid::default(), now_millis).map(DutyClaim::Settled);
        }
        let phase = self.prepare_duty_model_phase(handle, kind, extraction, now_millis);
        let (estate_storage, queue_checkpoints, wal_pages) = self.duty_checkpoint_targets(handle);
        Ok(DutyClaim::Work(DutyWork { kind, jobs: batch.into_iter().map(|(job, _)| job.id).collect(), lease,
            estate_storage, queue_checkpoints, wal_pages, phase }))
    }
}
