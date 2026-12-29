use super::super::*;
use queuekit::QueueClaimGate;
use std::sync::atomic::AtomicBool;

#[derive(Default)]
pub(super) struct CountingBasis {
    documents: u64,
}

impl CountingBasis {
    fn from_bytes(bytes: &[u8]) -> Result<Self, CorpusKitError> {
        let raw: [u8; 8] = bytes
            .try_into()
            .map_err(|_| CorpusKitError::DecodingFailure("counting basis".to_string()))?;
        Ok(Self { documents: u64::from_le_bytes(raw) })
    }
}

impl synapsekit::EmbeddingProvider for CountingBasis {
    fn model_id(&self) -> &str {
        "counting-basis-v1"
    }
    fn model_version(&self) -> &str {
        "1.0.0"
    }
    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }
    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        Ok(vec![1.0])
    }
}

impl crate::TrainableEmbeddingBasis for CountingBasis {
    fn train_on_corpus(&mut self, texts: &[&str]) {
        self.documents += texts.len() as u64;
    }
    fn accumulate_training(&mut self, texts: &[&str]) {
        self.documents += texts.len() as u64;
    }
    fn finalize_training(&mut self) {}
    fn serialize_basis(&self) -> Vec<u8> {
        self.documents.to_le_bytes().to_vec()
    }
    fn reconstruct_basis(&self, basis: &[u8]) -> Result<Box<dyn synapsekit::EmbeddingProvider>, CorpusKitError> {
        Ok(Box::new(Self::from_bytes(basis)?))
    }
    fn release_basis(&mut self) {}
    fn reconstruct_trainable_basis(&self, basis: &[u8]) -> Result<Box<dyn crate::TrainableEmbeddingBasis>, CorpusKitError> {
        Ok(Box::new(Self::from_bytes(basis)?))
    }
    fn add_to_counts(&mut self, _text: &str) {
        self.documents += 1;
    }
    fn serialize_counts(&self) -> Vec<u8> {
        self.documents.to_le_bytes().to_vec()
    }
    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError> {
        *self = Self::from_bytes(bytes)?;
        Ok(())
    }
    fn counts_vocabulary_size(&self) -> usize {
        self.documents as usize
    }
}

#[derive(Default)]
pub(super) struct SettleGate {
    pub(super) closed: AtomicBool,
}

impl QueueClaimGate for SettleGate {
    fn may_claim(&self) -> bool {
        !self.closed.load(Ordering::SeqCst)
    }
}

pub(super) fn pause_of(end: &ContentPassEnd) -> Option<Duration> {
    match end {
        ContentPassEnd::Pause(pause) => Some(*pause),
        _ => None,
    }
}
