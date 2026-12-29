use corpus_kit::encoder::{ComputePlacement, EncoderError, EncoderModelSpec, SpanEncoder};
use model_runtime_kit::protocol::{EncodeRequest, WorkerRequest};
use model_runtime_kit::HostedTextKind;

use crate::ChildSpanEncoder;

impl SpanEncoder for ChildSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }

    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(encode(self, HostedTextKind::Query, vec![text.to_owned()])?.swap_remove(0))
    }

    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if spans.is_empty() {
            return Ok(Vec::new());
        }
        encode(self, HostedTextKind::Span, spans.iter().map(|span| span.to_string()).collect())
    }

    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.exchange.placement()
    }
}

fn encode(encoder: &ChildSpanEncoder, text_kind: HostedTextKind, texts: Vec<String>)
    -> Result<Vec<Vec<f32>>, EncoderError> {
    let model = &encoder.spec.model_id;
    let response = encoder.exchange.exchange(model, encoder.compute_unit,
        |channel, directory| channel.host_span_encoder(directory),
        &|id| WorkerRequest { encode: Some(EncodeRequest { model: model.clone(), text_kind, texts: texts.clone() }),
            ..WorkerRequest::empty(id) })?;
    let vectors = response.encoding.map(|encoding| encoding.vectors).ok_or_else(||
        EncoderError::InferenceFailed(format!("{model}: mootai answered no encoding")))?;
    if vectors.len() != texts.len() {
        return Err(EncoderError::InferenceFailed(
            format!("{model}: mootai answered {} vectors for {} texts", vectors.len(), texts.len())));
    }
    if let Some(vector) = vectors.iter().find(|vector| vector.len() != encoder.spec.dim) {
        return Err(EncoderError::InferenceFailed(
            format!("{model}: mootai answered a vector of {} floats, expected {}", vector.len(), encoder.spec.dim)));
    }
    Ok(vectors)
}
