// embedding_model_config_impl.rs: `impl EmbeddingModelConfig`: trainability and basis reconstruction.

use super::*;

impl EmbeddingModelConfig {
    pub fn is_trainable(&self) -> bool {
        matches!(
            self,
            EmbeddingModelConfig::RandomIndexing { .. }
                | EmbeddingModelConfig::Lsa { .. }
        )
    }

    pub fn reconstruct(
        &self,
        basis: &[u8],
    ) -> Result<Box<dyn EmbeddingProvider>, CorpusKitError> {
        match self {
            EmbeddingModelConfig::RandomIndexing { provider }
            | EmbeddingModelConfig::Lsa { provider } => provider.reconstruct_basis(basis),
            EmbeddingModelConfig::Deterministic
            | EmbeddingModelConfig::Pretrained { .. } => Err(CorpusKitError::NotTrainable(
                "embedding model is not a trainable-basis provider; reconstruction \
                 from a serialized basis is only supported for RI/LSA"
                    .to_string(),
            )),
        }
    }
}
