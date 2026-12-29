//! The reference, timing and proof-output models, and the vector arithmetic of the Arctic proof.

use std::time::Instant;

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(super) struct Reference {
    pub(super) model_id: String,
    pub(super) revision: String,
    pub(super) dim: usize,
    pub(super) pooling: String,
    pub(super) query_prefix: String,
    pub(super) doc_prefix: String,
    pub(super) max_sequence: usize,
    pub(super) tokenizer_hash: String,
    pub(super) entries: Vec<ReferenceEntry>,
}

#[derive(Deserialize)]
pub(super) struct ReferenceEntry {
    pub(super) kind: String,
    pub(super) text: String,
    pub(super) encoded_text: String,
    pub(super) vector: Vec<f32>,
}

#[derive(Deserialize)]
pub(super) struct TimingInput {
    pub(super) source_pool_sha256: String,
    pub(super) samples: Vec<TimingSample>,
}

#[derive(Deserialize)]
pub(super) struct TimingSample {
    pub(super) query: String,
    pub(super) windows: Vec<String>,
}

#[derive(Serialize)]
pub(super) struct ProofOutput {
    pub(super) port: &'static str,
    pub(super) model_id: String,
    pub(super) revision: String,
    pub(super) cold_load_ms: f64,
    pub(super) timing_scope: &'static str,
    pub(super) timing_source_pool_sha256: String,
    pub(super) query_ms_20: Vec<f64>,
    pub(super) windows_750_ms_20: Vec<f64>,
    pub(super) query_plus_windows_ms_20: Vec<f64>,
    pub(super) median_query_ms_20: f64,
    pub(super) median_windows_750_ms_20: f64,
    pub(super) median_query_plus_windows_ms_20: f64,
    pub(super) audition_total_ms: Option<f64>,
    pub(super) query_to_span_int8_dot: Vec<f32>,
    pub(super) entries: Vec<ProofEntry>,
}

#[derive(Serialize)]
pub(super) struct ProofEntry {
    pub(super) kind: String,
    pub(super) text: String,
    pub(super) cosine_to_onnx: f64,
    pub(super) norm: f64,
    pub(super) vector: Vec<f32>,
    pub(super) int8_q: Vec<i8>,
    pub(super) int8_scale: f32,
    pub(super) int8_reconstruction_l2: f64,
}

fn dot(a: &[f32], b: &[f32]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(x, y)| f64::from(*x) * f64::from(*y))
        .sum()
}

pub(super) fn norm(v: &[f32]) -> f64 {
    dot(v, v).sqrt()
}

pub(super) fn cosine(a: &[f32], b: &[f32]) -> f64 {
    dot(a, b) / (norm(a) * norm(b))
}

pub(super) fn elapsed_ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1_000.0
}

pub(super) fn median(values: &[f64]) -> f64 {
    let mut values = values.to_vec();
    values.sort_by(f64::total_cmp);
    (values[values.len() / 2 - 1] + values[values.len() / 2]) / 2.0
}
