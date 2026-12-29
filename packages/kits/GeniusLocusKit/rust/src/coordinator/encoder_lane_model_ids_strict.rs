//! `EstateCoordinator::encoder_lane_model_ids_strict`: Every encoder lane of `handle` that may own
//! span rows for an item: every `encoder_models` registry row (a model that was active earlier in
//! the estate's life may still own span rows for the item) plus the encoder registered for this
//! session.

use super::*;

impl EstateCoordinator {
    /// Every encoder lane of `handle` that may own span rows for an item:
    /// every `encoder_models` registry row (a model that was active earlier
    /// in the estate's life may still own span rows for the item) plus the
    /// encoder registered for this session. Registry order (ascending model
    /// id) with the registered id appended when absent, so both ports issue
    /// the same deletes in the same order. A retired kg-fact's rows are
    /// deleted under these lanes (`delete_fact_vectors`), which may clear its
    /// bit 14 only when the registry read succeeded, so nothing here falls back.
    ///
    /// Fails with `EstateNotOpen` when the estate's storage is not retained,
    /// and with `UnderlyingEstateFailure` when `EncoderModelStore::all`
    /// fails.
    pub(crate) fn encoder_lane_model_ids_strict(
        &self,
        handle: &EstateHandle,
    ) -> Result<Vec<String>, GeniusLocusKitError> {
        let storage = self
            .storages
            .get(handle)
            .ok_or(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        let mut ids: Vec<String> =
            locus_kit::encoder_model_store::EncoderModelStore::new(Arc::clone(storage))
                .all()
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("encoder_models read: {e}"),
                })?
                .into_iter()
                .map(|row| row.model_id)
                .collect();
        if let Some(encoder) = self.span_encoders.get(handle) {
            let registered = encoder.spec().model_id.clone();
            if !ids.contains(&registered) {
                ids.push(registered);
            }
        }
        Ok(ids)
    }
}
