// embedding_provider_span_inference.rs: `EmbeddingProviderSpanInference`, `SpanInference` over an `EmbeddingProvider`.

use synapsekit::EmbeddingProvider;

use super::{EncoderError, SpanInference};

/// `SpanInference` over any `EmbeddingProvider` whose `embed_float` returns
/// the pooled vector (the named text providers).
///
/// Runs `embed_float` once per text: the provider's own inference seam is
/// the batch unit, so there is no second batching layer to disagree with
/// the model's. Provider errors surface as `EncoderError::InferenceFailed`.
pub struct EmbeddingProviderSpanInference<P: EmbeddingProvider>(pub P);

impl<P: EmbeddingProvider> SpanInference for EmbeddingProviderSpanInference<P> {
    fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        texts
            .iter()
            .map(|t| {
                self.0.embed_float(t).map_err(|e| {
                    EncoderError::InferenceFailed(format!("{}: {e:?}", self.0.model_id()))
                })
            })
            .collect()
    }
}
