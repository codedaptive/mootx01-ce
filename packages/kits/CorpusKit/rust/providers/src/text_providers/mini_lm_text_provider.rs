use corpus_kit::Tokenizer;

use crate::DeterministicTokenizer;
use super::InferenceFn;

mod embedding_provider;

// MARK: - Projection seeds
//
// Each constant is byte-identical to the Swift provider's
// `projectionSeed` default. The hex encodes an ASCII tag; the
// values MUST NOT drift from the Swift side or the same pooled
// vector would project to a different engram across ports, breaking
// the cross-port parity contract this module exists to hold.

/// "MINLM_v1", the projection seed. Equals the Swift provider's `projectionSeed`
/// (`0x4D49_4E4C_4D_5F76_31`).
const MINILM_PROJECTION_SEED: u64 = 0x4D49_4E4C_4D5F_7631;

// MARK: - MiniLMTextProvider

/// MiniLM-L6 v2 text embedding provider. 384-dimensional pooled
/// vector.
pub struct MiniLMTextProvider {
    model_id: String,
    model_version: String,
    tokenizer: Box<dyn Tokenizer>,
    projection_seed: u64,
    inference: InferenceFn,
}

impl MiniLMTextProvider {
    /// Build with the defaults (`model_id = "minilm-v6"`,
    /// `model_version = "1.0.0"`, `DeterministicTokenizer` with the
    /// MiniLM-L6 vocab id, the "MINLM_v1" projection seed) and a
    /// host-supplied inference seam.
    pub fn new(
        inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static,
    ) -> Self {
        Self::with_parameters(
            "minilm-v6",
            "1.0.0",
            Box::new(DeterministicTokenizer::with_parameters(
                "minilm-l6-v2",
                30_522,
                128,
            )),
            MINILM_PROJECTION_SEED,
            inference,
        )
    }

    /// Build with explicit identity, tokenizer, and seed. The host
    /// injects a real tokenizer here once the model bundle carries
    /// the WordPiece vocab. The seed is parameterized only for
    /// tests; production callers use [`MiniLMTextProvider::new`] so
    /// the seed stays the cross-port constant.
    pub fn with_parameters(
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        tokenizer: Box<dyn Tokenizer>,
        projection_seed: u64,
        inference: impl Fn(&[i32]) -> Result<Vec<f32>, String> + Send + Sync + 'static,
    ) -> Self {
        MiniLMTextProvider {
            model_id: model_id.into(),
            model_version: model_version.into(),
            tokenizer,
            projection_seed,
            inference: Box::new(inference),
        }
    }
}
