use super::{DutyDrainReport, DutyKind, DutyModelOutcome, DutyPaid, DutyRunOutput, YieldedRetrain};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn commit_duty_body(&mut self, handle: &EstateHandle, output: DutyRunOutput, now_millis: i64)
        -> Result<DutyDrainReport, GeniusLocusKitError> {
        let DutyRunOutput { kind, jobs, lease: _lease, outcome } = output;
        if let DutyModelOutcome::RetrainYielded(YieldedRetrain { span, reason }) = outcome {
            self.abandon_retrain(handle, span);
            self.note_pending_retrain_reason(handle, reason);
            self.release_duty_jobs(handle, kind, &jobs)?;
            return self.settle_duty_drain(handle, kind, 0, DutyPaid::default(), now_millis);
        }
        let root_rebuild = matches!(outcome, DutyModelOutcome::RootRebuild(_));
        match self.duty_outcome_paid(handle, kind, outcome, now_millis) {
            Ok(paid) => {
                if root_rebuild || paid.units > 0 || paid.facts_filed > 0 || paid.refused > 0 {
                    self.bump_recall_generation(handle);
                }
                if paid.advanced && !kind.settles_own_census() {
                    if kind == DutyKind::SpanEncode && paid.units >= self.provisioned_encoder_batch(handle) {
                        self.duty_batch_paid(handle, kind, paid.units);
                    } else {
                        self.duty_batch_ran(handle, kind);
                    }
                }
                for job in &jobs {
                    self.reply_duty(handle, job, queuekit::ObservationStatus::Done);
                }
                if paid.facts_filed > 0 {
                    self.note_facts_published(handle)?;
                }
                self.settle_duty_drain(handle, kind, jobs.len(), paid, now_millis)
            }
            Err(error @ GeniusLocusKitError::EstateNotOpen { .. }) => Err(error),
            Err(error) => {
                self.bump_recall_generation(handle);
                for job in &jobs {
                    self.reply_duty(handle, job, queuekit::ObservationStatus::DoneWithConcerns);
                }
                eprintln!("mootx01 duty {}: batch failed (estate {:?}): {error:?}", kind.wire_name(), handle.estate_uuid);
                Err(error)
            }
        }
    }
}
