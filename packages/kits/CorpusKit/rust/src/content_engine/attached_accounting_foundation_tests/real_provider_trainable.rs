// real_provider_trainable.rs: `RealProvider`'s `TrainableEmbeddingBasis` impl.

use crate::error::{CorpusKitError, CorpusKitResult};
use crate::TrainableEmbeddingBasis;
use synapsekit::EmbeddingProvider;
use super::real_provider::{decoding, RealProvider};

impl TrainableEmbeddingBasis for RealProvider {
    fn train_on_corpus(&mut self, texts: &[&str]) {
        self.accumulate_training(texts);
        self.finalize_training();
    }

    fn accumulate_training(&mut self, texts: &[&str]) {
        for text in texts {
            self.absorb(text);
        }
    }

    fn finalize_training(&mut self) {
        match self {
            Self::RandomIndexing(p) => p.finalize(),
            Self::Lsa(p) => p.finalize(),
        }
    }

    fn serialize_basis(&self) -> Vec<u8> {
        match self {
            Self::RandomIndexing(p) => p.serialize_basis(),
            Self::Lsa(p) => p.serialize_basis(),
        }
    }

    fn reconstruct_basis(
        &self,
        basis: &[u8],
    ) -> CorpusKitResult<Box<dyn EmbeddingProvider>> {
        Ok(Box::new(self.reconstructed(basis)?))
    }

    /// The store seams under test never release a trained basis, so the adapter keeps its state.
    fn release_basis(&mut self) {}

    fn reconstruct_trainable_basis(
        &self,
        basis: &[u8],
    ) -> CorpusKitResult<Box<dyn TrainableEmbeddingBasis>> {
        Ok(Box::new(self.reconstructed(basis)?))
    }

    fn add_to_counts(&mut self, text: &str) {
        self.absorb(text);
    }

    fn serialize_counts(&self) -> Vec<u8> {
        match self {
            Self::RandomIndexing(p) => p.serialize_counts(),
            Self::Lsa(p) => p.serialize_counts(),
        }
    }

    fn restore_counts(&mut self, bytes: &[u8]) -> CorpusKitResult<()> {
        match self {
            Self::RandomIndexing(p) => p.restore_counts(bytes).map_err(decoding),
            Self::Lsa(p) => p.restore_counts(bytes).map_err(decoding),
        }
    }

    fn counts_vocabulary_size(&self) -> usize {
        match self {
            Self::RandomIndexing(p) => p.vocabulary_size(),
            Self::Lsa(p) => p.vocabulary_size(),
        }
    }

    fn decompose_counts(&self) -> Option<(Vec<u8>, Vec<(String, Vec<u8>)>)> {
        match self {
            Self::RandomIndexing(p) => Some(p.decompose_counts()),
            Self::Lsa(_) => None,
        }
    }

    fn restore_counts_from_parts(
        &mut self,
        header: &[u8],
        terms: &[(String, Vec<u8>)],
    ) -> CorpusKitResult<()> {
        match self {
            Self::RandomIndexing(p) => p.restore_counts_from_parts(header, terms).map_err(decoding),
            Self::Lsa(_) => Err(CorpusKitError::DecodingFailure(
                "LSA counts are not term-decomposed".to_string(),
            )),
        }
    }
}
