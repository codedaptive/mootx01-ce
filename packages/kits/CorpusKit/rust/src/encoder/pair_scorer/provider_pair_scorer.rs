// provider_pair_scorer.rs: `ProviderPairScorer`, the concrete batched pair scorer.

use super::{PairInference, PairScorer};
use crate::encoder::compute_placement::ComputePlacement;
use crate::encoder::cross_encoder_profile::CrossEncoderProfile;
use crate::encoder::span_encoder::EncoderError;

/// The concrete pair scorer: profile + inference seam + batch size.
///
/// `score` slices its spans into `batch_size` chunks and hands each chunk
/// to the seam with the same query, so a pool of 30 candidates times 3
/// spans never queues 90 pairs of tokens at once.
pub struct ProviderPairScorer {
    profile: CrossEncoderProfile,
    inference: Box<dyn PairInference>,
    batch_size: usize,
}

impl ProviderPairScorer {
    /// Build a scorer for `profile` over `inference`. A `batch_size` of 0
    /// acts as 1.
    pub fn new(profile: CrossEncoderProfile, inference: Box<dyn PairInference>, batch_size: usize) -> Self {
        Self { profile, inference, batch_size: batch_size.max(1) }
    }

    /// Pairs per seam call.
    pub fn batch_size(&self) -> usize {
        self.batch_size
    }

    /// One seam call. Count and finiteness are checked here so a mis-wired
    /// model fails loudly instead of fusing a NaN into the head order.
    fn score_batch(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        let logits = self.inference.logits(query, spans)?;
        if logits.len() != spans.len() {
            return Err(EncoderError::InferenceFailed(format!(
                "{}: seam returned {} logits for {} pairs",
                self.profile.model_id,
                logits.len(),
                spans.len()
            )));
        }
        if let Some(bad) = logits.iter().position(|l| !l.is_finite()) {
            return Err(EncoderError::InferenceFailed(format!(
                "{}: seam returned a non-finite logit at pair {bad}",
                self.profile.model_id
            )));
        }
        Ok(logits)
    }
}

impl PairScorer for ProviderPairScorer {
    fn profile(&self) -> &CrossEncoderProfile {
        &self.profile
    }

    fn backend(&self) -> &str {
        self.inference.backend()
    }

    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.inference.compute_placement()
    }

    fn dead_reason(&self) -> Option<String> {
        self.inference.dead_reason()
    }

    fn score(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> {
        let mut out = Vec::with_capacity(spans.len());
        for chunk in spans.chunks(self.batch_size) {
            out.extend(self.score_batch(query, chunk)?);
        }
        Ok(out)
    }
}
