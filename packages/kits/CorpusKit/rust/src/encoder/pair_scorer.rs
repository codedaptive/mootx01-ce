//! The scorer never sorts, never fuses and never truncates the span list:
//! selection and fusion belong to the stage in GeniusLocusKit.

mod default_pair_batch_size;
mod pair_inference;
mod provider_pair_scorer;

use super::compute_placement::ComputePlacement;
use super::cross_encoder_profile::CrossEncoderProfile;
use super::span_encoder::EncoderError;

pub use default_pair_batch_size::DEFAULT_PAIR_BATCH_SIZE;
pub use pair_inference::PairInference;
pub use provider_pair_scorer::ProviderPairScorer;

pub trait PairScorer: Send + Sync {
    fn profile(&self) -> &CrossEncoderProfile;
    fn backend(&self) -> &str;
    fn score(&self, query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError>;
    fn compute_placement(&self) -> Option<ComputePlacement> {
        None
    }
    fn dead_reason(&self) -> Option<String> {
        None
    }
}
