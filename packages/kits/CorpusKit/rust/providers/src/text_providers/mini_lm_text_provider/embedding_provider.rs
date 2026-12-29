use corpus_kit::Tokenizer;
use engram_lib::Engram;
use substrate_ml::float_simhash;
use synapsekit::{EmbeddingProvider, SynapseKitError};

use crate::text_providers::InferenceFn;
use super::MiniLMTextProvider;

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. The SimHash
// projection used below is substrate_ml::float_simhash::project; do
// not hand-roll a projection.
// ─────────────────────────────────────────────────────────────────

// MARK: - Shared pipeline
//
// The embed / embed_float / embed_pair bodies are factored here.

/// Tokenize, run the host inference seam, and project the pooled
/// vector to a 256-bit engram. Returns `Engram::ZERO` for empty
/// input WITHOUT touching the inference seam — the empty-input
/// contract every `EmbeddingProvider` conformer shares.
fn embed_via_seam(
    text: &str,
    tokenizer: &dyn Tokenizer,
    inference: &InferenceFn,
    seed: u64,
) -> Result<Engram, SynapseKitError> {
    // EmbeddingProvider contract: empty input MUST return
    // Engram::ZERO. Short-circuit before the seam so the contract
    // holds even when the host closure would hash empty input to a
    // non-zero vector (or panic / error on it).
    if text.is_empty() {
        return Ok(Engram::ZERO);
    }
    let tokens = tokenizer.tokenize(text);
    let pooled = inference(&tokens).map_err(SynapseKitError::EmbeddingFailed)?;
    // float_simhash::project returns a Fingerprint256; Engram is a
    // type alias for Fingerprint256. The canonical projection IS the
    // engram — no reconstruction step.
    Ok(float_simhash::project(&pooled, seed))
}

/// Float lane source: the pooled vector the seam produces,
/// returned unprojected. Empty input returns `vec![]` per the
/// `embed_float` contract (no dense direction for the empty string).
/// One inference pass feeds both the binary engram and this vector.
fn embed_float_via_seam(
    text: &str,
    tokenizer: &dyn Tokenizer,
    inference: &InferenceFn,
) -> Result<Vec<f32>, SynapseKitError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let tokens = tokenizer.tokenize(text);
    inference(&tokens).map_err(SynapseKitError::EmbeddingFailed)
}

/// Single-pass override: runs the host inference seam once, then derives
/// both outputs from the pooled vector: the projected engram and the
/// float-lane vector. Corpus ingest needs both per chunk, and separate
/// `embed` and `embed_float` calls would run the model twice. Outputs are
/// byte-identical to those separate calls: empty input short-circuits before
/// the seam returning `(Engram::ZERO, vec![])`, the engram is
/// `float_simhash::project(pooled)`, and the float row is `pooled`.
fn embed_pair_via_seam(
    text: &str,
    tokenizer: &dyn Tokenizer,
    inference: &InferenceFn,
    seed: u64,
) -> Result<(Engram, Vec<f32>), SynapseKitError> {
    if text.is_empty() {
        return Ok((Engram::ZERO, Vec::new()));
    }
    let tokens = tokenizer.tokenize(text);
    let pooled = inference(&tokens).map_err(SynapseKitError::EmbeddingFailed)?;
    Ok((float_simhash::project(&pooled, seed), pooled))
}

impl EmbeddingProvider for MiniLMTextProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }
    fn model_version(&self) -> &str {
        &self.model_version
    }
    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        embed_via_seam(text, self.tokenizer.as_ref(), &self.inference, self.projection_seed)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        embed_float_via_seam(text, self.tokenizer.as_ref(), &self.inference)
    }
    fn embed_pair(&self, text: &str) -> Result<(Engram, Vec<f32>), SynapseKitError> {
        embed_pair_via_seam(text, self.tokenizer.as_ref(), &self.inference, self.projection_seed)
    }
}
