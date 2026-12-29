// real_provider_embedding.rs: `RealProvider`'s `EmbeddingProvider` impl.

use synapsekit::EmbeddingProvider;
use super::real_provider::RealProvider;

impl EmbeddingProvider for RealProvider {
    fn model_id(&self) -> &str {
        match self {
            Self::RandomIndexing(p) => EmbeddingProvider::model_id(p),
            Self::Lsa(p) => EmbeddingProvider::model_id(p),
        }
    }

    fn model_version(&self) -> &str {
        match self {
            Self::RandomIndexing(p) => EmbeddingProvider::model_version(p),
            Self::Lsa(p) => EmbeddingProvider::model_version(p),
        }
    }

    fn embed(&self, text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        match self {
            Self::RandomIndexing(p) => EmbeddingProvider::embed(p, text),
            Self::Lsa(p) => EmbeddingProvider::embed(p, text),
        }
    }

    fn embed_float(&self, text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        match self {
            Self::RandomIndexing(p) => EmbeddingProvider::embed_float(p, text),
            Self::Lsa(p) => EmbeddingProvider::embed_float(p, text),
        }
    }
}
