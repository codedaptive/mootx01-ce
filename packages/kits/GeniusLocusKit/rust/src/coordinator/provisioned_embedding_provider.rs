//! `EstateCoordinator::provisioned_embedding_provider`: Read back the provisioned
//! embedding-provider model_id, or `None` when the estate carries none.

use super::*;

impl EstateCoordinator {
    /// Read back the provisioned embedding-provider model_id, or `None` when
    /// the estate carries none. `None` means "use the deterministic default
    /// ensemble." The caller maps the model_id to a concrete provider.
    pub fn provisioned_embedding_provider(
        &self,
        handle: &EstateHandle,
    ) -> Result<Option<String>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        // meta() returns Ok(None) when the key is absent; Ok(Some("")) when
        // an empty string was stored. Callers treat Some("") the same as None
        // (unknown model_id → deterministic default).
        let value = estate
            .meta(Self::EMBEDDING_PROVIDER_META_KEY)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionedEmbeddingProvider".to_string(),
                reason: format!("provisioned_embedding_provider meta failed: {e}"),
            }))?;
        Ok(value)
    }
}
