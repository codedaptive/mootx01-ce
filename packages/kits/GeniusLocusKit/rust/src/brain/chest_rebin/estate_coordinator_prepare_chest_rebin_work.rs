use super::{failure, ChestRebinWork};
use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn prepare_chest_rebin_work(&self, handle: &EstateHandle, limit: usize, now: i64)
        -> Result<ChestRebinWork, GeniusLocusKitError> {
        let estate = self.estate_for_verb(handle).map_err(failure)?.clone();
        let checkpoints = self.fact_checkpoints(handle)?;
        let owed = self.duty_owed_scopes(handle, DutyKind::ChestRebin, now)?;
        Ok(ChestRebinWork { owed, limit, estate, checkpoints, now })
    }
}
