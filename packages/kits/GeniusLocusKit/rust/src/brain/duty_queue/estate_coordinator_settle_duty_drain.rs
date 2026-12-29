use super::duty_pass_requeues::duty_pass_requeues;
use super::duty_pass_settles_calm::duty_pass_settles_calm;
use super::{DutyDrainReport, DutyKind, DutyPaid};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn settle_duty_drain(&mut self, handle: &EstateHandle, kind: DutyKind, jobs_run: usize, paid: DutyPaid, now_millis: i64)
        -> Result<DutyDrainReport, GeniusLocusKitError> {
        let yielded = self.foreground_gate.is_busy();
        let remaining = if yielded { self.duty_census_held(handle, kind) } else { self.duty_debt_at(handle, kind, now_millis)? };
        let calm_units = if kind == DutyKind::FactsBackfill && paid.advanced { paid.units.max(1) } else { paid.units };
        if duty_pass_settles_calm(jobs_run, calm_units, yielded, paid.gave_way) {
            self.settle_duty_calm(handle, kind, calm_units, remaining, now_millis)?;
        }
        if duty_pass_requeues(kind, jobs_run, paid.advanced, remaining, yielded, paid.gave_way) {
            if paid.gave_way {
                self.send_duty_job(handle, kind, now_millis)?;
            } else {
                self.enqueue_duty(handle, kind, now_millis)?;
            }
        }
        Ok(DutyDrainReport { kind, jobs_run, units_paid: paid.units, refused: paid.refused, skipped_inadmissible: paid.skipped,
            remaining_debt: remaining, made_progress: paid.advanced, lease_held: false, retrain_outcome: paid.retrain_outcome })
    }
}
