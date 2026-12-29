// provider_span_encoder.rs: `ProviderSpanEncoder`, the concrete span encoder, and its batch step.

use substrate_kernel::float_vec_ops::l2_normalize;

use super::{EncoderError, SpanInference};
use crate::encoder::spec::EncoderModelSpec;

/// The concrete span encoder: spec + pooled inference seam + batch size +
/// thread count.
///
/// `encode_spans` slices its input into `batch_size` chunks and hands each
/// chunk to the seam; the manifest key `encoder_batch` sets `batch_size` at
/// activation. With `threads` above 1 the chunks are encoded on that many
/// scoped threads at once, each chunk still one seam call, and the output
/// is reassembled in input order: the vectors are the same as the
/// one-thread run, only the wall clock differs. The seam is `Sync`, so the
/// threads share it by reference and no model is copied.
pub struct ProviderSpanEncoder {
    pub(super) spec: EncoderModelSpec,
    pub(super) inference: Box<dyn SpanInference>,
    pub(super) batch_size: usize,
    pub(super) threads: usize,
}

impl ProviderSpanEncoder {
    /// Build an encoder for `spec` over `inference`. A `batch_size` of 0
    /// acts as 1; one thread until `with_threads` says otherwise.
    pub fn new(spec: EncoderModelSpec, inference: Box<dyn SpanInference>, batch_size: usize) -> Self {
        Self { spec, inference, batch_size: batch_size.max(1), threads: 1 }
    }

    /// Encode chunks on `threads` scoped threads at once; 0 acts as 1.
    pub fn with_threads(mut self, threads: usize) -> Self {
        self.threads = threads.max(1);
        self
    }

    /// Spans per seam call in `encode_spans`.
    pub fn batch_size(&self) -> usize {
        self.batch_size
    }

    /// Seam calls run at once in `encode_spans`.
    pub fn threads(&self) -> usize {
        self.threads
    }

    /// One chunk of `encode_spans`: prefix each span, then one seam call.
    pub(super) fn encode_chunk(&self, chunk: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        let prefixed: Vec<String> =
            chunk.iter().map(|s| format!("{}{}", self.spec.doc_prefix, s)).collect();
        self.encode_batch(&prefixed)
    }

    /// One seam call: pooled vectors in, unit vectors out. Dimension and count are checked
    /// here so a mis-wired model fails loudly instead of writing wrong-length rows.
    pub(super) fn encode_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EncoderError> {
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        let pooled = self.inference.pooled_batch(&refs)?;
        if pooled.len() != texts.len() {
            return Err(EncoderError::InferenceFailed(format!(
                "{}: seam returned {} vectors for {} texts",
                self.spec.model_id,
                pooled.len(),
                texts.len()
            )));
        }
        pooled
            .into_iter()
            .map(|v| {
                // Empty text has no direction: the zero vector dots to 0
                // against every query and never wins a span.
                if v.is_empty() {
                    return Ok(vec![0.0; self.spec.dim]);
                }
                if v.len() != self.spec.dim {
                    return Err(EncoderError::InferenceFailed(format!(
                        "{}: seam returned dim {}, spec dim {}",
                        self.spec.model_id,
                        v.len(),
                        self.spec.dim
                    )));
                }
                Ok(l2_normalize(v))
            })
            .collect()
    }
}
