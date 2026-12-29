use super::*;

impl EstateCoordinator {
    pub(crate) fn request_matrix_refresh_for_verb(
        &mut self, verb: &str, handle: &EstateHandle, now_millis: i64,
        limits: crate::matrix::MatrixRefreshLimits, training_only: bool,
    ) -> Result<(crate::matrix::MatrixRefreshDisposition, crate::matrix::MatrixRefreshTicket), VerbDispatchError> {
        self.estate_for_verb(handle)?;
        let storage = self.storages.get(handle).cloned().ok_or_else(|| VerbError::UnderlyingEstateFailure {
            verb: verb.into(), reason: "estate has no registered storage".into()
        })?;
        let initial = self.matrix_tiers.get(handle).cloned();
        let frozen = self.matrix_frozen_handles.contains(handle);
        let worker = self.matrix_refresh_workers.entry(*handle).or_insert_with(||
            crate::matrix::MatrixRefreshWorker::new(storage, uuid_to_str(&handle.estate_uuid), initial, frozen));
        worker.request(now_millis, limits, training_only).map_err(|e|
            remap_matrix(verb, &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
