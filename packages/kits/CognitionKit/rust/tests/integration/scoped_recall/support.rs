//! Setup for the scoped-recall tests: the fixed clock and the keyword span encoder.

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling as EncoderPooling, SpanEncoder};

pub(super) const NOW: i64 = 1_700_000_000;

/// Deterministic 4-dim span encoder. Each keyword family owns an axis
/// (`kayak` 0, `bruno`/`petrov` 2, `email` 3); a text with none of them
/// points along axis 1. The vector is L2-normalised, as a real encoder's is:
/// unnormalised, the cue hit [0, 0, 1, 1] would score 1.0 against the fact's
/// subject half, tying the target's 1.0 against the body half, and the tie
/// would fall to the random drawer ids. The window is wider than any fixture
/// text, so every drawer is exactly one span. Same rule as the Swift twin's
/// `KeywordEncoder`.
pub(super) struct KeywordEncoder {
    spec: EncoderModelSpec,
}

impl KeywordEncoder {
    pub(super) fn new() -> Self {
        KeywordEncoder {
            spec: EncoderModelSpec {
                model_id: "stub-scoped-encoder-w64".to_string(),
                model_version: "v1".to_string(),
                dim: 4,
                query_prefix: String::new(),
                doc_prefix: String::new(),
                pooling: EncoderPooling::Mean,
                tokenizer_hash: "stub".to_string(),
                window_words: 64,
                overlap_divisor: 2,
                max_spans: 4,
                max_sequence: 256,
            },
        }
    }

    fn vector(text: &str) -> Vec<f32> {
        let t = text.to_lowercase();
        let mut v = vec![0.0f32; 4];
        if t.contains("kayak") {
            v[0] = 1.0;
        }
        if t.contains("bruno") || t.contains("petrov") {
            v[2] = 1.0;
        }
        if t.contains("email") {
            v[3] = 1.0;
        }
        if v == [0.0, 0.0, 0.0, 0.0] {
            v[1] = 1.0;
        }
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        v.into_iter().map(|x| x / norm).collect()
    }
}

impl SpanEncoder for KeywordEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(Self::vector(text))
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|s| Self::vector(s)).collect())
    }
}
