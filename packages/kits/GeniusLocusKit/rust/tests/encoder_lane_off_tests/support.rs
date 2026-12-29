// Shared setup for the encoder-lane-off tests: the fixture clock, the spy
// resolver, the recorded-row stub encoder and the lane and span-row readers.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::span_rerank::encoder_spec_from_row;
use genius_locus_kit::{DrainStatus, EstateCoordinator, ModelDirectoryResolving};
use synapsekit::{SpanVectorRow, VectorStore};

pub(super) const NOW: i64 = 1_790_000_000_000; // millis since epoch

/// Records every model id the resolver is asked for and answers `None`, so
/// no real model loads. Twin of the Swift `SpyResolver`.
pub(super) struct SpyResolver(pub(super) Arc<Mutex<Vec<String>>>);

impl ModelDirectoryResolving for SpyResolver {
    fn model_dir_for(&self, model_id: &str) -> Option<PathBuf> {
        self.0.lock().unwrap().push(model_id.to_string());
        None
    }
}

/// Deterministic span encoder carrying the RECORDED model's spec (the
/// bundled `encoder_models` row), so the duty writes rows under the id the
/// registry names. Stands in for the real model load, which needs a model
/// directory on disk; `dim` matches the spec so the row store accepts it.
/// Twin of the Swift `RecordedRowStubEncoder`.
pub(super) struct RecordedRowStubEncoder {
    spec: EncoderModelSpec,
}

impl RecordedRowStubEncoder {
    pub(super) fn new() -> Self {
        RecordedRowStubEncoder {
            spec: encoder_spec_from_row(&EstateCoordinator::default_encoder_model_row(true)),
        }
    }

    fn vector(&self) -> Vec<f32> {
        let mut v = vec![0.0f32; self.spec.dim];
        v[0] = 1.0;
        v
    }
}

impl SpanEncoder for RecordedRowStubEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(self.vector())
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| self.vector()).collect())
    }
}

pub(super) fn span_rows(store: &VectorStore, id: &str, model: &str) -> Vec<SpanVectorRow> {
    store.span_vectors(&[id], model).expect("span_vectors").remove(id).unwrap_or_default()
}

pub(super) fn lane(coord: &EstateCoordinator, h: &EstateHandle, name: &str) -> DrainStatus {
    coord
        .drain_statuses_at(h, NOW)
        .expect("drain_statuses")
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("{name} lane"))
}

pub(super) fn requested_since(calls: &Arc<Mutex<Vec<String>>>, before: usize) -> Vec<String> {
    calls.lock().unwrap()[before..].to_vec()
}
