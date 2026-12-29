// A provider whose counts are one fixed whole blob, so persist takes the whole-blob branch.
use super::*;

// ─── Vocabulary observation: fixtures ────────────────────────────────────────

/// A provider that does not decompose. Its counts are one complete, fixed blob
/// (`WHOLEBLOB_COUNTS`), so persist takes the whole-blob branch. It keeps the
/// trait's default `decompose_counts() == None`. Only the surface the persist
/// path reaches has behaviour; the basis and restore-trainable surfaces return
/// errors because no case here calls them.
pub(crate) struct FixedWholeBlobProvider;

impl synapsekit::EmbeddingProvider for FixedWholeBlobProvider {
    fn model_id(&self) -> &str {
        WHOLEBLOB_MODEL
    }

    fn model_version(&self) -> &str {
        MODEL_VERSION
    }

    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }
}

impl TrainableEmbeddingBasis for FixedWholeBlobProvider {
    fn train_on_corpus(&mut self, _texts: &[&str]) {}

    fn accumulate_training(&mut self, _texts: &[&str]) {}

    fn finalize_training(&mut self) {}

    fn serialize_basis(&self) -> Vec<u8> {
        Vec::new()
    }

    fn reconstruct_basis(
        &self,
        _basis: &[u8],
    ) -> Result<Box<dyn synapsekit::EmbeddingProvider>, CorpusKitError> {
        Err(CorpusKitError::DecodingFailure(
            "fixed whole-blob fixture does not reconstruct".to_string(),
        ))
    }

    fn release_basis(&mut self) {}

    fn reconstruct_trainable_basis(
        &self,
        _basis: &[u8],
    ) -> Result<Box<dyn TrainableEmbeddingBasis>, CorpusKitError> {
        Err(CorpusKitError::DecodingFailure(
            "fixed whole-blob fixture does not reconstruct".to_string(),
        ))
    }

    fn add_to_counts(&mut self, _text: &str) {}

    fn serialize_counts(&self) -> Vec<u8> {
        WHOLEBLOB_COUNTS.to_vec()
    }

    fn restore_counts(&mut self, _bytes: &[u8]) -> Result<(), CorpusKitError> {
        Ok(())
    }

    fn counts_vocabulary_size(&self) -> usize {
        WHOLEBLOB_VOCAB_SIZE
    }
}
