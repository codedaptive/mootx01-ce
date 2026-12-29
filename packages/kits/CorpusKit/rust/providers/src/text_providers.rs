//! Named text embedding providers (`MiniLMTextProvider`) over a host-supplied
//! inference seam.
//!
//! # The seam, and what each provider owns
//!
//! These providers own:
//! 1. **Model identity**: `model_id` / `model_version`, tagging every stored
//!    vector per spec I-4.
//! 2. **A tokenizer**, held internally (the `EmbeddingProvider` trait carries no
//!    tokenizer). Every named provider holds a `DeterministicTokenizer` by
//!    default; see the tokenizer note below.
//! 3. **A model-specific projection seed**, byte-identical across ports, so the
//!    same pooled vector projects to the same 256-bit engram on every platform.
//! 4. **Post-processing**: the pooled vector is fed straight into
//!    `substrate_ml::float_simhash::project`, the conformance-gated SimHash.
//!    The float lane returns the pooled vector unprojected.
//!
//! # What the host supplies
//!
//! `inference: Fn(&[i32]) -> Result<Vec<f32>, String>` is the model pass. The
//! host wraps whatever runtime it uses. The kit bundles no model weights and
//! links no ML-runtime crate (external deps are prohibited by C-1 doctrine).
//! The seam carries the same payload on every platform: token IDs in, pooled
//! float vector out.
//!
//! # Bit-identity scope
//!
//! The embedding values depend on the host's model bundle, so they are not a
//! property of either port. The kit guarantees that for any shared (tokens to
//! pooled vector) pair, both ports produce the same engram and the same float
//! lane output: they share the projection seed and the substrate SimHash. The
//! `DeterministicTokenizer` folds token strings through `substrate_types::fnv`,
//! so the no-host pipeline is bit-identical too.
//!
//! # Tokenizer note
//!
//! The model tokenizer (BERT WordPiece for MiniLM) is not implemented here,
//! because the host owns it. A host bundle that carries the real vocab
//! constructs the provider with its own tokenizer; the `tokenizer` field is
//! injectable for that reason. When no host tokenizer is supplied,
//! `DeterministicTokenizer` is the fallback: stable per token, but its IDs match
//! no model vocabulary, so a real model fed these IDs yields garbage. It is
//! acceptable only for the
//! no-host conformance pipeline and BM25 fixtures, never for production recall
//! against a real model.

mod inference_fn;
mod mini_lm_text_provider;

pub use inference_fn::InferenceFn;
pub use mini_lm_text_provider::MiniLMTextProvider;

// MARK: - Tests
//
// Unit-level tests of the seam behaviour that a shared fixture cannot cover
// (e.g. that empty input never reaches a panicking host closure).

#[cfg(test)]
mod tests;
