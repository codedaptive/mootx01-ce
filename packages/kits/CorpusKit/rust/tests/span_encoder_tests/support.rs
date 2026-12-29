// The fake provider, the thread-recording seam, and the spec and norm helpers the span encoder tests share.
use std::sync::Mutex;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, Pooling};
use engram_lib::Engram;
use synapsekit::{EmbeddingProvider, SynapseKitError};

/// Records every text `embed_float` receives and returns a pooled vector
/// keyed off the text bytes (distinct per input, NOT unit-length).
pub(super) struct FakeProvider {
    pub(super) dim: usize,
    pub(super) seen: Mutex<Vec<String>>,
}

impl EmbeddingProvider for FakeProvider {
    fn model_id(&self) -> &str {
        "fake-w60"
    }
    fn model_version(&self) -> &str {
        "0"
    }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        Ok(Engram::ZERO)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        self.seen.lock().unwrap().push(text.to_string());
        if text.is_empty() {
            return Ok(Vec::new());
        }
        // Key off the TAIL of the text: every span shares the prefix bytes,
        // so a head-keyed fake would return one vector for all of them.
        let bytes = text.as_bytes();
        Ok((0..self.dim)
            .map(|d| ((bytes[bytes.len() - 1 - (d % bytes.len())] % 13) as f32) + 1.0 + d as f32)
            .collect())
    }
}

pub(super) fn spec(dim: usize, query_prefix: &str, doc_prefix: &str) -> EncoderModelSpec {
    EncoderModelSpec {
        model_id: "fake-w60".into(),
        model_version: "0".into(),
        dim,
        query_prefix: query_prefix.into(),
        doc_prefix: doc_prefix.into(),
        pooling: Pooling::Mean,
        tokenizer_hash: String::new(),
        window_words: 60,
        overlap_divisor: 2,
        max_spans: 32,
        max_sequence: 128,
    }
}

pub(super) struct DeadReasonSpanInference(pub(super) Option<String>);

impl corpus_kit::encoder::SpanInference for DeadReasonSpanInference {
    fn pooled_batch(&self, _: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> { Ok(vec![]) }
    fn dead_reason(&self) -> Option<String> { self.0.clone() }
}

pub(super) fn norm(v: &[f32]) -> f32 {
    v.iter().map(|x| x * x).sum::<f32>().sqrt()
}

/// A seam that records the thread each call ran on and sleeps briefly so
/// four workers over five chunks overlap; a chunk whose first span is
/// "fail" errors.
pub(super) struct ThreadRecordingSeam {
    pub(super) threads: Mutex<Vec<std::thread::ThreadId>>,
    pub(super) dim: usize,
}

impl corpus_kit::encoder::SpanInference for ThreadRecordingSeam {
    fn pooled_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.threads.lock().unwrap().push(std::thread::current().id());
        std::thread::sleep(std::time::Duration::from_millis(20));
        if texts.first().is_some_and(|t| t.ends_with("fail")) {
            return Err(EncoderError::InferenceFailed("seam refused the chunk".into()));
        }
        Ok(texts
            .iter()
            .map(|t| {
                let bytes = t.as_bytes();
                (0..self.dim)
                    .map(|d| ((bytes[bytes.len() - 1 - (d % bytes.len())] % 13) as f32) + 1.0 + d as f32)
                    .collect()
            })
            .collect())
    }
}
