//! `EstateCoordinator::activate_span_encoder_if_provisioned`: Activate the span encoder when the
//! estate's embedding provider is provisioned as the encoder; a no-op otherwise.

use super::*;

impl EstateCoordinator {
    /// Activate the span encoder when the estate is provisioned for it; a no-op otherwise.
    pub fn activate_span_encoder_if_provisioned(
        &mut self,
        handle: &EstateHandle,
        seed_if_absent: bool,
    ) -> Result<(), GeniusLocusKitError> {
        let provisioned = matches!(
            self.estate_for(handle)?.meta(Self::EMBEDDING_PROVIDER_META_KEY),
            Ok(Some(ref id)) if id == Self::ENCODER_PROVIDER_ID
        );
        if provisioned {
            self.activate_span_encoder(handle, seed_if_absent);
        }
        Ok(())
    }
}
