//! Tests for `FloatSimHashEmbeddingProvider`: model identity, deterministic embed,
//! distinct projection seeds, inference failure surfacing, and empty-input contract.
//! Uses pinned local seeds and injected inference closures rather than the
//! text-provider convenience constructors (which live in corpus-kit-providers).

mod embed;
mod embed_pair;

use engram_lib::Engram;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use synapsekit::{EmbeddingProvider, FloatSimHashEmbeddingProvider};

// Projection seeds are owned by the concrete text providers in
// corpus-kit-providers; the test pins its own values to exercise the
// generic constructor and the distinct-seed behavior.
const MINILM_SEED: u64 = 0x4D49_4E4C_4D_5F76_31;
const MPNET_SEED: u64 = 0x4D50_4E45_54_5F76_31;
const GEMMA_SEED: u64 = 0x454D_4247_4D_5F76_31;

/// Constant 384-dim vector for MiniLM-shaped inference.
fn minilm_inference(_text: &str) -> Result<Vec<f32>, String> {
    Ok(vec![0.1; 384])
}

/// Constant 768-dim vector for mpnet / EmbeddingGemma.
fn mpnet_inference(_text: &str) -> Result<Vec<f32>, String> {
    Ok(vec![0.5; 768])
}
