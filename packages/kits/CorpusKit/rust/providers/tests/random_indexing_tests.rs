//! Rust leg of the cross-language bit-identity gate for
//! `RandomIndexingProvider`.
//!
//! Reads the shared cross-port canonical fixture:
//!   `Tests/SharedVectors/ri_canonical_vectors.json`
//! Rust deserializes the shared JSON and
//! asserts bit-for-bit equality on:
//!   - Index vector nonzero positions and signs for probe terms.
//!   - Raw (unnormalised) context vector float-bit patterns after
//!     training on the pinned mini-corpus.
//!   - Document embedding Engram blocks (block0..block3) and
//!     float-vector bit patterns for probe texts.
//!
//! Any divergence in these assertions means the PRNG sequence, the FNV
//! seed, the context accumulation, the L2 normalisation, or the
//! FloatSimHash projection has drifted between ports. Fix the port that
//! diverged, not the test.
//!
//! ## Why inline binary rather than a runtime path
//!
//! The fixture is embedded at compile time with `include_bytes!`. This removes
//! any runtime path dependency and makes the test hermetic (it passes even when
//! run from a different CWD).

mod canonical_index_vectors;
mod canonical_trained_vectors;
mod provider_behaviour;
mod support;
