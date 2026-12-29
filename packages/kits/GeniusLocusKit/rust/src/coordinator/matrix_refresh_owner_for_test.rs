//! `EstateCoordinator::matrix_refresh_owner_for_test`: Test seam: the estate's refresh owner,
//! created on first use with the same arguments `request_matrix_refresh` passes.

use super::*;

impl EstateCoordinator {
    /// Test seam: the estate's refresh owner, created on first use with the same
    /// arguments `request_matrix_refresh` passes. A test arms the owner's seams
    /// before its first pass, then compares identity after the rebuild.
    #[cfg(feature = "test-seams")]
    pub fn matrix_refresh_owner_for_test(
        &mut self, handle: &EstateHandle,
    ) -> Result<Arc<crate::matrix::MatrixRefreshWorker>, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        let storage = self.storages.get(handle).cloned().ok_or_else(|| VerbError::UnderlyingEstateFailure {
            verb: "requestMatrixRefresh".into(), reason: "estate has no registered storage".into()
        })?;
        let initial = self.matrix_tiers.get(handle).cloned();
        let frozen = self.matrix_frozen_handles.contains(handle);
        Ok(self.matrix_refresh_workers.entry(*handle).or_insert_with(||
            crate::matrix::MatrixRefreshWorker::new(storage, uuid_to_str(&handle.estate_uuid), initial, frozen)).clone())
    }
}
