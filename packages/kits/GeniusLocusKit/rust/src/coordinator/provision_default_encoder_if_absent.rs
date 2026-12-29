//! `EstateCoordinator::provision_default_encoder_if_absent`: Provision the span encoder as the
//! estate's default recall stage: writes `embedding_provider = "encoder"` when the manifest carries
//! no `embedding_provider` key (or an empty one) and returns `Ok(true)`; an estate that already
//! names a provider — the encoder or any other id — is left untouched and `Ok(false)` is returned.

use super::*;

impl EstateCoordinator {
    /// Provision the span encoder as the estate's default recall stage: writes
    /// `embedding_provider = "encoder"` when the manifest carries no
    /// `embedding_provider` key (or an empty one) and returns `Ok(true)`; an
    /// estate that already names a provider — the encoder or any other id —
    /// is left untouched and `Ok(false)` is returned.
    ///
    /// Who calls it: the two paths that bring an
    /// estate to the current format. `provision` and every product create
    /// path call it right after the estate opens and before the sub-stores
    /// are wired, so a fresh estate activates the encoder on its first open;
    /// the `mootx01 upgrade` span-encode step writes the same key so a
    /// migrated CE 1.0.x estate activates on its next open. Serve-time opens
    /// of an existing estate never write it.
    pub fn provision_default_encoder_if_absent(
        &self,
        handle: &EstateHandle,
    ) -> Result<bool, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if let Some(existing) = self.provisioned_embedding_provider(handle)? {
            if !existing.is_empty() {
                return Ok(false);
            }
        }
        self.provision_embedding_provider(handle, Self::ENCODER_PROVIDER_ID)?;
        Ok(true)
    }
}
