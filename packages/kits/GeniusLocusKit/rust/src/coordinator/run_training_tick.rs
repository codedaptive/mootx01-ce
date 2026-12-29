//! `EstateCoordinator::run_training_tick`.

use super::*;

impl EstateCoordinator {
    pub fn run_training_tick(
        &mut self, handle: &EstateHandle, now_millis: i64,
    ) -> Result<String, VerbDispatchError> {
        let (disposition, _) = self.request_matrix_refresh_for_verb("runTrainingTick", handle, now_millis, Default::default(), true)?;
        Ok(format!("training refresh {disposition:?}; threshold evaluated by background owner"))
    }
}
