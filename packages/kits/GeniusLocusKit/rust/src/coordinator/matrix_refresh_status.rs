//! `EstateCoordinator::matrix_refresh_status`.

use super::*;

impl EstateCoordinator {
    pub fn matrix_refresh_status(&self, handle: &EstateHandle) -> Result<crate::matrix::MatrixRefreshStatus, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        let mut status = if let Some(storage)=self.storages.get(handle) {
            crate::matrix::MatrixRecordStore::new(storage.clone()).status_metadata(&uuid_to_str(&handle.estate_uuid))
                .map_err(|e| remap_matrix("matrixRefreshStatus", &uuid_to_str(&handle.estate_uuid), e))?
        } else { Default::default() };
        if let Some(worker)=self.matrix_refresh_workers.get(handle) {
            let execution=worker.status();status.phase=execution.phase;status.reason=execution.reason;
        }
        Ok(status)
    }
}
