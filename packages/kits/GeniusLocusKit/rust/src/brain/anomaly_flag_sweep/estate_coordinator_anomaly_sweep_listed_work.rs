use super::roster_rows::failure;
use super::AnomalySweepWork;
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};

impl EstateCoordinator {
    pub(crate) fn anomaly_sweep_listed_work(
        &self,
        handle: &EstateHandle,
        limit: usize,
        now: i64,
    ) -> Result<Option<AnomalySweepWork>, GeniusLocusKitError> {
        let estate = self.estate_for_verb(handle).map_err(failure)?.clone();
        let checkpoints = self.fact_checkpoints(handle)?;
        Ok(self.anomaly_sweep_owed_containers(handle, now)?
            .map(|owed| AnomalySweepWork { estate, checkpoints, containers: owed.into_iter().take(limit).collect() }))
    }
}
