// brain/duty_queue/estate_coordinator_enqueue_duty.rs — the coordinator's
// single-occupancy duty producer.

use super::{DutyKind, RetrainBasisReason};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub fn enqueue_duty(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<bool, GeniusLocusKitError> {
        if kind == DutyKind::RetrainBasis {
            return Err(GeniusLocusKitError::RetrainBasisReasonRequired);
        }
        self.estate_for(handle)?;
        if self.foreground_gate.is_busy() {
            return Ok(false);
        }
        if self.duty_queued.borrow().get(handle).is_some_and(|set| set.contains(&kind)) {
            return Ok(false);
        }
        if kind == DutyKind::SpanEncode && self.span_encode_lane_off_reason(handle).is_some() {
            return Ok(false);
        }
        if kind.queues_on_debt() && (!self.duty_calm_allows_queue(handle, kind, now_millis)? || self.duty_debt_at(handle, kind, now_millis)? == 0) {
            return Ok(false);
        }
        if kind == DutyKind::FactExtraction && self.fact_extraction_work_status(handle, now_millis)?.runnable == 0 {
            return Ok(false);
        }
        self.send_duty_job(handle, kind, now_millis)
    }

    pub fn enqueue_owed_duties(&self, handle: &EstateHandle, now_millis: i64) -> Result<(), GeniusLocusKitError> {
        self.estate_for(handle)?;
        self.fold_duty_census(handle, now_millis)?;
        for kind in DutyKind::RESIDENT {
            if self.duty_queued.borrow().get(handle).is_some_and(|set| set.contains(&kind)) || !self.owed_duty_due(handle, kind)
                || !self.duty_calm_allows_queue(handle, kind, now_millis)? {
                continue;
            }
            if kind == DutyKind::RetrainBasis {
                self.enqueue_retrain_basis(handle, RetrainBasisReason::CensusDebt, now_millis)?;
            } else {
                self.send_duty_job(handle, kind, now_millis)?;
            }
        }
        Ok(())
    }

    fn owed_duty_due(&self, handle: &EstateHandle, kind: DutyKind) -> bool {
        if !self.duty_prerequisite_met(handle, kind)
            || (kind == DutyKind::SpanEncode && self.span_encode_lane_off_reason(handle).is_some())
            || (kind == DutyKind::RetrainBasis && self.last_reindex_completed.borrow().get(handle) == Some(&false)) {
            return false;
        }
        if kind == DutyKind::RootRebuild {
            return self.estate_for(handle).ok()
                .is_some_and(|estate| crate::coordinator::root_rebuild_meta_pending(estate).is_ok_and(|pending| pending));
        }
        let held = self.duty_census.borrow().get(handle)
            .filter(|census| !census.dirty.contains(&kind))
            .and_then(|census| census.counts.get(&kind).copied());
        match (held, kind) {
            (None, _) => true,
            (Some(count), DutyKind::WingLexicon) => count.saturating_sub(self.held_wing_refusals_owed(handle)) > 0,
            (Some(count), _) => count > 0,
        }
    }
}
