mod configured_encode_threads;
mod default_encoder_batch_size;
mod embedding_provider_span_inference;
mod encode_threads_environment_key;
mod encoder_error;
mod provider_span_encoder;
mod provider_span_encoder_impl;
mod span_inference;

use super::compute_placement::ComputePlacement;
use super::spec::EncoderModelSpec;

pub use configured_encode_threads::configured_encode_threads;
pub use default_encoder_batch_size::DEFAULT_ENCODER_BATCH_SIZE;
pub use embedding_provider_span_inference::EmbeddingProviderSpanInference;
pub use encode_threads_environment_key::ENCODE_THREADS_ENVIRONMENT_KEY;
pub use encoder_error::EncoderError;
pub use provider_span_encoder::ProviderSpanEncoder;
pub use span_inference::SpanInference;

pub trait SpanEncoder: Send + Sync {
    fn spec(&self) -> &EncoderModelSpec;
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError>;
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError>;
    fn compute_placement(&self) -> Option<ComputePlacement> {
        None
    }
    fn dead_reason(&self) -> Option<String> {
        None
    }
}
