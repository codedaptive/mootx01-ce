use super::{DutyDrainReport, DutyKind, DutyRetrainOutcome};
use crate::brain::calm_schedule::idle_start_allows;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// The report of a drain of `kind` that stands down before its lease and claim, or `None` when it may claim:
    /// a busy foreground gate, a foreground call within 30 s (unless the job has waited 600 s), a back-off not run
    /// out on an unchanged estate, a span-encode lane that is off, or fact extraction with no runnable source.
    pub(crate) fn duty_entry_stand_down(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64)
        -> Result<Option<DutyDrainReport>, GeniusLocusKitError> {
        let stood_down = |remaining_debt| Some(DutyDrainReport { kind, jobs_run: 0, units_paid: 0, refused: 0,
            skipped_inadmissible: 0, remaining_debt, made_progress: false, lease_held: false,
            retrain_outcome: DutyRetrainOutcome::NoRetrainRan });
        if self.foreground_gate.is_busy() {
            return Ok(stood_down(self.duty_census_held(handle, kind)));
        }
        let (queued_at, has_next_attempt) = self.duty_census.borrow().get(handle).map_or((None, false), |census| (
            census.queued_at_millis.get(&kind).copied(),
            census.calm.get(&kind).and_then(|calm| calm.next_attempt_at_millis).is_some(),
        ));
        if !idle_start_allows(self.foreground_gate.last_left_millis(), queued_at, now_millis)
            || (has_next_attempt && !self.duty_calm_allows_queue(handle, kind, now_millis)?) {
            return Ok(stood_down(self.duty_census_held(handle, kind)));
        }
        if kind == DutyKind::SpanEncode && self.span_encode_lane_off_reason(handle).is_some() {
            return Ok(stood_down(self.duty_debt_at(handle, kind, now_millis)?));
        }
        if kind == DutyKind::FactExtraction && self.fact_extraction_work_status(handle, now_millis)?.runnable == 0 {
            return Ok(stood_down(self.duty_census_held(handle, kind)));
        }
        Ok(None)
    }
}
