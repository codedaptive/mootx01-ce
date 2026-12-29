//! `EstateCoordinator::EMBEDDING_PROVIDER_META_KEY`: The estate-manifest key carrying the
//! OPTIMIZER-OWNED embedding-provider selection: a plain string holding the `EmbeddingProvider`
//! model_id of the provider the Corpus ensemble should use for this estate.
//! `EstateCoordinator::provision_embedding_provider`: Provision the optimizer-owned
//! embedding-provider selection on an estate: stored as a plain string (the `EmbeddingProvider`
//! model_id) under `"embedding_provider"`.

use super::*;

impl EstateCoordinator {
    /// The estate-manifest key carrying the OPTIMIZER-OWNED embedding-provider
    /// selection: a plain string holding the `EmbeddingProvider` model_id of
    /// the provider the Corpus ensemble should use for this estate.
    ///
    /// Absent key → the default Random Indexing ensemble; GLK owns per-wing LSA.
    /// No estate migration required.
    pub const EMBEDDING_PROVIDER_META_KEY: &str = "embedding_provider";

    /// Provision the optimizer-owned embedding-provider selection on an estate:
    /// stored as a plain string (the `EmbeddingProvider` model_id) under
    /// `"embedding_provider"`. No JSON encoding — the value IS the model_id.
    ///
    /// The Rust port does not implement ML embedding providers (sanctioned
    /// Swift-only divergence: `NaturalLanguage` is Apple-only). This constant
    /// and these methods exist so the manifest key has one definition and the
    /// provision/read surface is available to integration tests and
    /// any future Rust consumer (e.g. a federation relay reading estate config).
    pub fn provision_embedding_provider(
        &self,
        handle: &EstateHandle,
        model_id: &str,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        // The value is a plain string — no JSON encoding needed.
        estate
            .set_meta(Self::EMBEDDING_PROVIDER_META_KEY, model_id)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionEmbeddingProvider".to_string(),
                reason: format!("provision_embedding_provider set_meta failed: {e}"),
            }))
    }
}
