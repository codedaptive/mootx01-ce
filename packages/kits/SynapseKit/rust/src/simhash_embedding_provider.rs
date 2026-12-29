//! `FloatSimHashEmbeddingProvider` -- the concrete
//! `EmbeddingProvider` in synapsekit.
//!
//! The provider holds a stable `projection_seed` and an injectable
//! inference closure that turns text into a dense `Vec<f32>`. The
//! closure result is fed through
//! `substrate_ml::float_simhash::project` (the canonical SimHash
//! projection, gated by the substrate's conformance harness) to obtain the
//! 256-bit `Engram`.
//!
//! SynapseKit owns neither tokenization, model bundles, nor model
//! identity. Concrete text providers that carry a tokenizer and a
//! model-specific projection seed (MiniLM, mpnet, EmbeddingGemma)
//! live in corpus-kit-providers and conform to the `EmbeddingProvider` trait.
//! This provider is the low-level "host supplies inference, kit supplies the
//! canonical projection" building block; the caller passes the projection seed.

mod embedding_provider_impl;

/// Provider that uses `FloatSimHash` for the float-vector to
/// engram projection. The host application supplies the inference
/// closure (typically wrapping an ONNX model or similar).
pub struct FloatSimHashEmbeddingProvider {
    model_id: String,
    model_version: String,
    projection_seed: u64,
    inference: Box<dyn Fn(&str) -> Result<Vec<f32>, String> + Send + Sync + 'static>,
}

impl FloatSimHashEmbeddingProvider {
    /// Build a provider with the given identifiers, projection
    /// seed (FloatSimHash hyperplane seed), and inference closure.
    pub fn new(
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        projection_seed: u64,
        inference: impl Fn(&str) -> Result<Vec<f32>, String> + Send + Sync + 'static,
    ) -> Self {
        FloatSimHashEmbeddingProvider {
            model_id: model_id.into(),
            model_version: model_version.into(),
            projection_seed,
            inference: Box::new(inference),
        }
    }

}
