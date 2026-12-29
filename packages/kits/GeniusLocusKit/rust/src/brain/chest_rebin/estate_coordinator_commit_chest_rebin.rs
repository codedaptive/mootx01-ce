use super::{ChestRebinRan, ChestRebinStep};
use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn commit_chest_rebin(&self, handle: &EstateHandle, ran: ChestRebinRan) -> Result<usize, GeniusLocusKitError> {
        if let Some(error) = ran.error {
            return Err(error);
        }
        let mut rebinned = 0usize;
        for step in ran.steps {
            match step {
                ChestRebinStep::Settled(scope) => self.duty_scope_paid(handle, DutyKind::ChestRebin, &scope),
                ChestRebinStep::Rebinned(scope, standing) => {
                    standing.iter().for_each(|container| self.owe_anomaly_sweep_container(handle, container));
                    self.duty_scope_paid(handle, DutyKind::ChestRebin, &scope);
                    rebinned += 1;
                }
            }
        }
        if ran.gave_way {
            self.duty_batch_ran(handle, DutyKind::ChestRebin);
        }
        Ok(rebinned)
    }
}
