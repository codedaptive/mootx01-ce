//! `EstateCoordinator::seed_default_encoder_model_in`: Seed the bundled encoder as the active
//! `encoder_models` row when `registry` holds no active row; returns `true` when a row was written.

use super::*;

impl EstateCoordinator {
    /// Seed the bundled encoder as the active `encoder_models` row when
    /// `registry` holds no active row; returns `true` when a row was written.
    /// An estate that already carries an active row keeps it: a later audition
    /// winner is a row swap through `EncoderModelStore::activate(model_id:)`,
    /// never a reseed.
    pub fn seed_default_encoder_model_in(
        registry: &locus_kit::encoder_model_store::EncoderModelStore,
    ) -> Result<bool, LocusKitError> {
        if registry.active()?.is_some() {
            return Ok(false);
        }
        registry.upsert(&Self::default_encoder_model_row(true))?;
        Ok(true)
    }
}
