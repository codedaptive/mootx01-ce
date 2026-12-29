// SpanEncoderQuerySeam: CorpusKit's SpanEncoder as the stage's query seam.

use std::sync::Arc;

use super::{SpanRerankEncoding, SpanRerankError};

/// CorpusKit `SpanEncoder` as the stage's query seam.
pub struct SpanEncoderQuerySeam(pub Arc<dyn corpus_kit::encoder::SpanEncoder>);

impl SpanRerankEncoding for SpanEncoderQuerySeam {
    fn model_id(&self) -> &str {
        &self.0.spec().model_id
    }

    fn model_spec(&self) -> Option<corpus_kit::encoder::EncoderModelSpec> {
        Some(self.0.spec().clone())
    }

    fn encode_query(&self, text: &str) -> Result<Vec<f32>, SpanRerankError> {
        self.0.encode_query(text).map_err(|e| SpanRerankError(e.to_string()))
    }
}
