// brain/span_encode_duty/span_encode_test_support.rs — the span-encode tests'
// fake encoders, writer and estate context.
// Over 150 lines: the shared fixtures of the span-encode tests; the conversion splits a test file only past 300 lines.

use corpus_kit::encoder::{EncoderModelSpec, SpanEncoder};
use synapsekit::vector_store::SpanVectorInput;

use super::{SpanEncodeContext, SpanVectorWriter};

// Fake encoder that returns identity-like float vectors.
pub(super) struct FakeEncoder {
    pub(super) spec: EncoderModelSpec,
}

impl FakeEncoder {
    pub(super) fn new() -> Self {
        FakeEncoder {
            spec: EncoderModelSpec {
                model_id: "test-model".into(),
                model_version: "v1".into(),
                dim: 4,
                query_prefix: "Q:".into(),
                doc_prefix: "D:".into(),
                pooling: corpus_kit::encoder::Pooling::Mean,
                tokenizer_hash: "abc".into(),
                window_words: 3,
                overlap_divisor: 2,
                max_spans: 4,
                max_sequence: 512,
            },
        }
    }
}

impl SpanEncoder for FakeEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, corpus_kit::encoder::EncoderError> {
        Ok(vec![0.5_f32, -0.5, 0.25, -0.25])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, corpus_kit::encoder::EncoderError> {
        // Return a simple non-zero float vector for each span.
        Ok(spans.iter().map(|_| vec![0.5_f32, -0.5, 0.25, -0.25]).collect())
    }
}

pub(super) struct FakeWriter {
    // Mutex instead of RefCell: SpanVectorWriter requires Send + Sync.
    pub(super) calls: std::sync::Mutex<Vec<(String, Vec<SpanVectorInput>)>>,
    pub(super) events: std::sync::Mutex<Vec<&'static str>>,
}

impl FakeWriter {
    pub(super) fn new() -> Self { FakeWriter { calls: std::sync::Mutex::new(vec![]), events: std::sync::Mutex::new(vec![]) } }
    pub(super) fn call_count(&self) -> usize { self.calls.lock().unwrap().len() }
}

impl SpanVectorWriter for FakeWriter {
    fn write_span_vectors(&self, item_id: &str, _model_id: &str, _model_version: &str, spans: &[SpanVectorInput]) -> Result<(), String> {
        self.calls.lock().unwrap().push((item_id.to_string(), spans.to_vec()));
        self.events.lock().unwrap().push("write");
        Ok(())
    }
    fn begin_batch(&self) -> Result<(), String> {
        self.events.lock().unwrap().push("begin");
        Ok(())
    }
    fn end_batch(&self) -> Result<(), String> {
        self.events.lock().unwrap().push("end");
        Ok(())
    }
}

pub(super) struct FakeContext {
    drawers: Vec<(String, String)>,
    // Mutex instead of RefCell: SpanEncodeContext requires Send + Sync.
    indexed: std::sync::Mutex<Vec<String>>,
    // The drawer state the liveness recheck sees, when it differs from
    // the pending snapshot: `None` = erased (missing or tombstoned),
    // `Some(text)` = rewritten. Drawers without an entry read back their
    // snapshot content. The pending read deliberately ignores this map:
    // it models the snapshot taken BEFORE the erase or rewrite landed.
    live_overrides: std::sync::Mutex<std::collections::HashMap<String, Option<String>>>,
}

impl FakeContext {
    pub(super) fn new(drawers: Vec<(String, String)>) -> Self {
        FakeContext {
            drawers,
            indexed: std::sync::Mutex::new(vec![]),
            live_overrides: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }
    pub(super) fn indexed_ids(&self) -> Vec<String> { self.indexed.lock().unwrap().clone() }
    /// Erase `id` after the pending snapshot: the recheck sees no drawer.
    pub(super) fn erase_after_snapshot(&self, id: &str) {
        self.live_overrides.lock().unwrap().insert(id.to_string(), None);
    }
    /// Rewrite `id` after the pending snapshot: the recheck sees `content`.
    pub(super) fn rewrite_after_snapshot(&self, id: &str, content: &str) {
        self.live_overrides.lock().unwrap().insert(id.to_string(), Some(content.to_string()));
    }
}

impl SpanEncodeContext for FakeContext {
    fn pending_span_encode_batch(&self, limit: usize) -> Result<Vec<(String, String)>, String> {
        // Return only drawers not yet indexed (bit-27 simulation).
        let indexed = self.indexed.lock().unwrap();
        Ok(self.drawers.iter()
            .filter(|(id, _)| !indexed.contains(id))
            .take(limit)
            .cloned()
            .collect())
    }
    fn set_span_indexed(&self, drawer_id: &str, indexed: bool) -> Result<(), String> {
        if indexed {
            self.indexed.lock().unwrap().push(drawer_id.to_string());
        } else {
            self.indexed.lock().unwrap().retain(|id| id != drawer_id);
        }
        Ok(())
    }
    fn live_span_encode_content(&self, drawer_id: &str) -> Result<Option<String>, String> {
        if let Some(overridden) = self.live_overrides.lock().unwrap().get(drawer_id) {
            return Ok(overridden.clone());
        }
        Ok(self
            .drawers
            .iter()
            .find(|(id, _)| id == drawer_id)
            .map(|(_, content)| content.clone()))
    }
}

// ADR-028 E1: a fake encoder that counts its calls and fails on a span
// text carrying `poison`, so a batch holding one bad drawer fails as a
// batch and only that drawer fails on its own.
pub(super) struct CountingEncoder {
    spec: EncoderModelSpec,
    calls: std::sync::Mutex<usize>,
}

impl CountingEncoder {
    pub(super) fn new() -> Self {
        CountingEncoder { spec: FakeEncoder::new().spec, calls: std::sync::Mutex::new(0) }
    }
    pub(super) fn calls(&self) -> usize { *self.calls.lock().unwrap() }
}

impl SpanEncoder for CountingEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, corpus_kit::encoder::EncoderError> {
        Ok(vec![0.5_f32, -0.5, 0.25, -0.25])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, corpus_kit::encoder::EncoderError> {
        *self.calls.lock().unwrap() += 1;
        if spans.iter().any(|s| s.contains("poison")) {
            return Err(corpus_kit::encoder::EncoderError::InferenceFailed("poisoned".into()));
        }
        Ok(spans.iter().map(|_| vec![0.5_f32, -0.5, 0.25, -0.25]).collect())
    }
}

pub(super) enum Script {
    Fail(corpus_kit::encoder::EncoderError),
    WrongCount,
    Live,
}

pub(super) struct ScriptedEncoder {
    spec: EncoderModelSpec,
    script: Script,
}

impl ScriptedEncoder {
    pub(super) fn new(script: Script) -> Self {
        ScriptedEncoder { spec: FakeEncoder::new().spec, script }
    }
}

impl SpanEncoder for ScriptedEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.spec }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, corpus_kit::encoder::EncoderError> {
        Ok(vec![0.5_f32, -0.5, 0.25, -0.25])
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, corpus_kit::encoder::EncoderError> {
        match &self.script {
            Script::Fail(error) => Err(error.clone()),
            Script::WrongCount => Ok(spans.iter().skip(1).map(|_| vec![0.5_f32, -0.5, 0.25, -0.25]).collect()),
            Script::Live => Ok(spans.iter().map(|_| vec![0.5_f32, -0.5, 0.25, -0.25]).collect()),
        }
    }
}
