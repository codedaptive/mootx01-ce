//! Shared setup of the span-encoder lane guard and load tests, beside
//! `span_encoder_lane_support`: an encoder whose batch fails and whose
//! per-item fallback meets a dead model, owed facts, and a model resolver
//! that counts what it is asked.
#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EstateCoordinator, ModelDirectoryResolving};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::{KGFact, KGFactOrigin};
use synapsekit::{SpanVectorRow, VectorStore};

use crate::span_encoder_lane_support::NOW;

/// Twin of Swift `FatalFallbackEncoder`: the first `encode_spans` fails with
/// `InferenceFailed("batch")`, every later one with `ModelDead("fallback")`.
/// Counts the calls that reach it.
pub struct FatalFallbackEncoder {
    spec: EncoderModelSpec,
    calls: Arc<AtomicUsize>,
}

impl FatalFallbackEncoder {
    pub fn new() -> Self {
        FatalFallbackEncoder { spec: EncoderModelSpec::floor(), calls: Arc::new(AtomicUsize::new(0)) }
    }

    /// The count of encodes that reached this encoder, readable after it is registered.
    pub fn calls(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.calls)
    }
}

impl SpanEncoder for FatalFallbackEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(Vec::new())
    }
    fn encode_spans(&self, _spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            return Err(EncoderError::InferenceFailed("batch".into()));
        }
        Err(EncoderError::ModelDead("fallback".into()))
    }
}

/// File `count` facts, `subject 0` and on; each owes its two vectors while
/// no encoder is registered (or a deferral is open).
pub fn file_facts(coord: &EstateCoordinator, handle: &EstateHandle, count: usize) {
    for i in 0..count {
        coord
            .add_kg_fact_with_id_and_origin(handle, &format!("fact-{i}"), &format!("subject {i}"), "is",
                "SigTestObject", "", &KGFactOrigin::default(), NOW)
            .expect("file fact");
    }
}

/// Capture `count` drawers of distinct plain words; each owes its span rows.
pub fn capture_drawers(coord: &EstateCoordinator, handle: &EstateHandle, count: usize) {
    for i in 0..count {
        let frame = CaptureFrame::new(
            format!("span encoder lane drawer {i} about the alpha project"),
            CaptureChannel::Typed,
            "span-encoder-lane",
            LatticeAnchor::udc("000"),
            "span-encoder-lane",
            "test-v1",
        );
        coord.capture(handle, frame, NOW).expect("capture");
    }
}

/// The facts of `handle` owed their vectors.
pub fn fact_debt(coord: &EstateCoordinator, handle: &EstateHandle) -> usize {
    coord.estate_for(handle).unwrap().count_fact_vector_debt().unwrap()
}

/// The drawers of `handle` owed their span rows.
pub fn span_debt(coord: &EstateCoordinator, handle: &EstateHandle) -> usize {
    coord.estate_for(handle).unwrap().count_span_index_debt().unwrap()
}

pub fn file_named_fact(coord: &EstateCoordinator, handle: &EstateHandle, id: &str) {
    coord.add_kg_fact_with_id_and_origin(handle, id, "alpha project", "is owned by", "the beta team", "", &KGFactOrigin::default(), NOW).unwrap();
}

pub fn fact_rows(store: &VectorStore, id: &str, model: &str) -> Vec<SpanVectorRow> {
    store.span_vectors(&[id], model).unwrap().remove(id).unwrap_or_default()
}

pub fn stored_fact(coord: &EstateCoordinator, handle: &EstateHandle, id: &str) -> KGFact {
    coord.estate_for(handle).unwrap().all_kg_facts_including_retired().unwrap()
        .into_iter().find(|fact| fact.id == id).unwrap()
}

pub struct CountingModelResolver(pub Arc<AtomicUsize>);

impl ModelDirectoryResolving for CountingModelResolver {
    fn model_dir_for(&self, _model_id: &str) -> Option<PathBuf> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Some(PathBuf::from("/nonexistent/span-encoder-model"))
    }
}
