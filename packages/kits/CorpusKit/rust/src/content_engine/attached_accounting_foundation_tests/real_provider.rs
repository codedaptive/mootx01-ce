// real_provider.rs: `RealProvider`, a real RandomIndexing or LSA provider behind the trait seam.

use crate::error::{CorpusKitError, CorpusKitResult};
use crate::tokenizer::default_keyword_tokens;
use corpus_kit_providers::random_indexing::RI_WINDOW;
use corpus_kit_providers::{LsaProvider, RandomIndexingProvider, LSA_PROJECTION_SEED};
use super::test_constants::SPLIT_MODEL;

/// A real RandomIndexing or LSA provider. Every trait method forwards to the concrete
/// provider's inherent method. The only logic here is the tokenization the RandomIndexing
/// trait impl applies before `train`, and the LSA counts path, which goes through the
/// public `train` because the anchor-only builder is private to the providers crate.
pub(super) enum RealProvider {
    RandomIndexing(RandomIndexingProvider),
    Lsa(LsaProvider),
}

pub(super) fn fresh_ri() -> RealProvider {
    RealProvider::RandomIndexing(RandomIndexingProvider::new())
}

pub(super) fn fresh_lsa() -> RealProvider {
    RealProvider::Lsa(LsaProvider::new(3, 30, LSA_PROJECTION_SEED))
}

pub(super) fn fresh_for(model_id: &str) -> RealProvider {
    if model_id == SPLIT_MODEL {
        fresh_ri()
    } else {
        fresh_lsa()
    }
}

pub(super) fn decoding(error: impl std::fmt::Display) -> CorpusKitError {
    CorpusKitError::DecodingFailure(error.to_string())
}

impl RealProvider {
    pub(super) fn doc_count(&self) -> usize {
        match self {
            Self::RandomIndexing(p) => p.document_count(),
            Self::Lsa(p) => p.document_count(),
        }
    }

    /// One document into the maintained counts.
    pub(super) fn absorb(&mut self, text: &str) {
        match self {
            Self::RandomIndexing(p) => {
                let terms = default_keyword_tokens(text);
                let refs: Vec<&str> = terms.iter().map(String::as_str).collect();
                p.train(&refs, RI_WINDOW);
            }
            Self::Lsa(p) => p.train(text),
        }
    }

    pub(super) fn reconstructed(&self, basis: &[u8]) -> CorpusKitResult<RealProvider> {
        Ok(match self {
            Self::RandomIndexing(_) => {
                Self::RandomIndexing(RandomIndexingProvider::from_serialized_basis(basis).map_err(decoding)?)
            }
            Self::Lsa(_) => Self::Lsa(LsaProvider::from_serialized_basis(basis).map_err(decoding)?),
        })
    }
}
