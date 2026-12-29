// span_inference.rs: `SpanInference`, the pooled-vector inference seam a `ProviderSpanEncoder` drives.

use super::EncoderError;
use crate::encoder::compute_placement::ComputePlacement;

pub trait SpanInference: Send + Sync {
    fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError>;
    fn compute_placement(&self) -> Option<ComputePlacement> {
        None
    }
    fn dead_reason(&self) -> Option<String> {
        None
    }
}
