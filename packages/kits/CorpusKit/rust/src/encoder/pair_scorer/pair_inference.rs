// pair_inference.rs: `PairInference`, the pair-logit inference seam a `ProviderPairScorer` drives.

use crate::encoder::compute_placement::ComputePlacement;
use crate::encoder::span_encoder::EncoderError;

pub trait PairInference: Send + Sync {
    fn backend(&self) -> &str;
    fn logits(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError>;
    fn compute_placement(&self) -> Option<ComputePlacement> {
        None
    }
    fn dead_reason(&self) -> Option<String> {
        None
    }
}
