//! Random Indexing distributional-semantics embedding provider.
//!
//!
//! Implements the *context-accumulation* (distributional) form of RI:
//!   1. Each term gets a sparse ternary index vector in R^D.
//!   2. A term's context vector is the sum of index vectors of
//!      co-occurring terms within a sliding window over a corpus.
//!   3. A document/query embedding is the pooled context vector of its
//!      distinct terms: IDF-weighted sum, L2-normalised, corpus-mean
//!      direction removed, L2-normalised (`distributional_pooling`).
//!
//! This is a GENUINE distributional method — "car" and "vehicle"
//! share similar context vectors when they co-occur with the same
//! neighbours ("drive", "road", "engine"). It captures co-occurrence
//! meaning, not surface form. Decision D-1 requires that the dense lane not misstate
//! what it computes.
//!
//! The provider conforms to `synapsekit::EmbeddingProvider`:
//!   `embed_float(_)` → the D-dimensional pooled unit vector
//!   `embed(_)`       → `float_simhash::project` of that vector (Engram)
//!
//! ## Constants (documented, cross-port identical)
//!
//!   D        = 2048   Dimensionality of index/context vectors.
//!   K        = 10     Nonzero positions per index vector (sparse ternary).
//!   WINDOW   = 4      Co-occurrence window radius (±4 terms).
//!
//! ## Index vector generation (precise PRNG call sequence)
//!
//! For term T (lowercased), seed = `substrate_types::fnv::hash64(T)`.
//! rng = `SplitMix64::new(seed)`.
//! Emit exactly 2*K PRNG draws in interleaved (position, sign) pairs:
//!   for i in 0..K:
//!     pos  = rng.next() % D      → position in [0, D)
//!     sign = (rng.next() & 1) == 1 ? +1.0 : -1.0
//!   write (pos, sign) into the dense vector; if pos collides the
//!   last sign wins. Total draws: 2*K = 20. No platform RNG; no
//!   rejection loop; call count is constant so cross-port PRNG
//!   sequences are always identical.
//!
//! D=2048=2^11 so `% D` is exact (no bias). Modulo is equivalent to
//! masking the low 11 bits: `n % 2048 == n & 2047`. Either form is fine;
//! we use `% D` for readability.
//!
//! ## Lifecycle
//!
//!   `train`     — accumulate context vectors AND the per-term document
//!                 frequency (one call = one document).
//!   `finalize`  — fit the IDF table and the corpus-mean direction from the
//!                 accumulated counts. Required before embedding.
//!   `embed` / `embed_float` / `embed_pair` — pool through the fitted basis.
//!
//! ## Projection seed
//!
//!   RI_PROJECTION_SEED = 0x5249_5F56_315F_4D58  ("RI_V1_MX")
//!   Model ID = "random-indexing-v1",  version = "1.1.0"
//!
//! Decision B: signal #2 of the semantic fusion.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// FNV hashing: substrate_types::fnv::hash64 (I-25)
// SplitMix64: substrate_ml::random_walks::SplitMix64
// FloatSimHash projection: substrate_ml::float_simhash::project
// Float-vector ops: substrate_kernel::float_vec_ops (via distributional_pooling)
//
// These are conformance-gated substrate primitives. Using them here
// ensures bit-identity against the Swift port and against the
// canonical test vectors. Never reimplement inline.
// ─────────────────────────────────────────────────────────────────

mod random_indexing_provider;
mod ri_basis_magic;
mod ri_counts_magic;
mod ri_dimension;
mod ri_index_vector;
mod ri_nonzeros;
mod ri_projection_seed;
mod ri_window;

// MARK: - Constants
//
// Values must stay byte-identical across ports. A change lands in both ports
// at once, with the canonical test vectors regenerated.

pub use random_indexing_provider::RandomIndexingProvider;
pub use ri_basis_magic::RI_BASIS_MAGIC;
pub use ri_counts_magic::RI_COUNTS_MAGIC;
pub use ri_dimension::RI_DIMENSION;
pub use ri_index_vector::ri_index_vector;
pub use ri_nonzeros::RI_NONZEROS;
pub use ri_projection_seed::RI_PROJECTION_SEED;
pub use ri_window::RI_WINDOW;

// MARK: - Unit tests

#[cfg(test)]
mod tests;
