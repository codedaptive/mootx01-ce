//! `EstateCoordinator::active_encoder_model_record`: The active `encoder_models` row for `handle`,
//! read strictly: `Ok(None)` when the registry holds no active row; `EstateNotOpen` when the
//! handle is not in the estate registry (a closed or stale handle); and `UnderlyingEstateFailure` when
//! the registry read fails.

use super::*;

impl EstateCoordinator {
    /// The active `encoder_models` row for `handle`, read strictly:
    /// `Ok(None)` when the registry holds no active row; `EstateNotOpen` when
    /// the handle is not in the estate registry (a closed or stale handle); and
    /// `UnderlyingEstateFailure` when the registry read fails. There is no
    /// substitute model: a caller that gets `Ok(None)` or an error has no
    /// encoder for this estate.
    pub fn active_encoder_model_record(
        &self,
        handle: &EstateHandle,
    ) -> Result<Option<locus_kit::encoder_model_store::EncoderModelRow>, VerbDispatchError> {
        let not_open = || VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid };
        // The open check is the registry, as everywhere in the coordinator; the
        // storage lookup after it only takes the storage.
        self.estate_for(handle).map_err(|_| not_open())?;
        let storage = self.storages.get(handle).ok_or_else(not_open)?;
        locus_kit::encoder_model_store::EncoderModelStore::new(Arc::clone(storage))
            .active()
            .map_err(|e| {
                VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: "activeEncoderModelRecord".to_string(),
                    reason: format!("encoder_models read: {e}"),
                })
            })
    }
}
