//! LSA (Latent Semantic Analysis) distributional-semantics embedding provider.
//!
//! Semantic fusion signal: LSA/SVD provider in the dense recall lane.
//!
//! ## Algorithm
//!
//!   1. Build a term-document matrix M (numDocs × vocabSize) with
//!      TF-IDF weighting:
//!        tf(t, d)   = ln(1 + raw_count(t, d))
//!        idf(t)     = ln((N + 1) / (df(t) + 1))
//!        tfidf(t,d) = tf(t, d) * idf(t)
//!      CANONICAL tokenizer: corpus_kit::default_keyword_tokens.
//!
//!   2. Run JacobiSvd::decompose on M with the requested rank k:
//!        M ≈ U · diag(Σ) · Vᵀ
//!      where U is numDocs × k, Σ is k×k, Vᵀ is k × vocabSize.
//!
//!   3. Document embedding (training corpus):
//!        docVec(d) = U[d] · Σ   (L2-normalised)
//!
//!   4. Query embedding (fold-in formula for unseen text):
//!        queryVec[r] = (1 / σ_r) * dot(Vt[r], tfidf_q)   (L2-normalised)
//!
//! ## Constants
//!
//!   LSA_PROJECTION_SEED = 0x4C53415F56315F4D  ("LSA_V1_M" in ASCII)
//!   Model ID = "lsa-v1",  version = "1.1.0"
//!   Default rank = 64
//!   SVD sweeps = 30 (pinned for cross-port bit-identity)

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// JacobiSvd:   substrate_ml::svd::JacobiSvd (deterministic, cross-port)
// FloatSimHash: substrate_ml::float_simhash::project
// FloatVecOps: substrate_kernel::float_vec_ops::l2_normalize
// tokenizer:   corpus_kit::default_keyword_tokens
//
// These are conformance-gated substrate primitives.
// ─────────────────────────────────────────────────────────────────

mod lsa_basis_magic;
mod lsa_counts_magic;
mod lsa_default_rank;
mod lsa_projection_seed;
mod lsa_provider;

pub use lsa_basis_magic::LSA_BASIS_MAGIC;
pub use lsa_counts_magic::LSA_COUNTS_MAGIC;
pub use lsa_default_rank::LSA_DEFAULT_RANK;
pub use lsa_projection_seed::LSA_PROJECTION_SEED;
pub use lsa_provider::LsaProvider;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests;
