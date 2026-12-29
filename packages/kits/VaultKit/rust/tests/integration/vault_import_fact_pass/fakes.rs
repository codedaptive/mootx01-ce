use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling as EncoderPooling, SpanEncoder};

pub(super) struct StubEncoder {
    spec: EncoderModelSpec,
}

impl StubEncoder {
    pub(super) fn new() -> Self {
        StubEncoder {
            spec: EncoderModelSpec {
                model_id: "stub-vault-fact-encoder".to_string(),
                model_version: "v1".to_string(),
                dim: 4,
                query_prefix: String::new(),
                doc_prefix: String::new(),
                pooling: EncoderPooling::Mean,
                tokenizer_hash: "stub".to_string(),
                window_words: 4,
                overlap_divisor: 2,
                max_spans: 4,
                max_sequence: 256,
            },
        }
    }
}

impl SpanEncoder for StubEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vec![1.0, 0.0, 0.0, 0.0])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0, 0.0, 0.0]).collect())
    }
}
