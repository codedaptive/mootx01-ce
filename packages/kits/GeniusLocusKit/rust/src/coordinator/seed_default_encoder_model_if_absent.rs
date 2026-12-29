//! `EstateCoordinator::seed_default_encoder_model_if_absent`: `seed_default_encoder_model_in` over
//! the estate's own storage (`storages[handle]`).

use super::*;

impl EstateCoordinator {
    /// `seed_default_encoder_model_in` over the estate's own storage
    /// (`storages[handle]`). A stale or quiesced handle answers the usual
    /// `estate_for_verb` error; an
    /// open handle whose store exposes no storage returns `Ok(false)`. Maps
    /// the LocusKitError into a `VerbDispatchError` the way the neighbouring
    /// manifest helpers do.
    pub fn seed_default_encoder_model_if_absent(
        &self,
        handle: &EstateHandle,
    ) -> Result<bool, VerbDispatchError> {
        self.estate_for_verb(handle)?;
        let Some(storage) = self.storages.get(handle) else {
            // An open handle over a store without a Storage: nothing to seed.
            return Ok(false);
        };
        let registry = locus_kit::encoder_model_store::EncoderModelStore::new(Arc::clone(storage));
        Self::seed_default_encoder_model_in(&registry).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "seedDefaultEncoderModelIfAbsent".to_string(),
                reason: e.to_string(),
            })
        })
    }
}
