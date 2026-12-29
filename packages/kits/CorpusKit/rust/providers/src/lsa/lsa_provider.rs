use std::collections::HashMap;

use crate::term_document_counts::TermDocumentCounts;

mod accessors;
mod codec;
mod construction;
mod embedding_provider;
mod finalize;
mod projection;
mod trainable_embedding_basis;

// MARK: - LsaProvider

/// LSA distributional-semantics embedding provider.
///
/// ## Lifecycle
///
///   1. `train(document)` — call once per training document.
///   2. `finalize()` — build TF-IDF matrix and run JacobiSvd.
///   3. `embed` / `embed_float` — fold query into LSA space.
///
/// ## Thread safety
///
/// `LsaProvider` is NOT Send during training. After `finalize()`,
/// the struct is read-only and can be wrapped in an Arc for sharing.
pub struct LsaProvider {
    model_id: String,
    model_version: String,

    /// Requested LSA rank k.
    pub rank: usize,

    /// Number of Jacobi sweeps. Pinned at 30 for cross-port bit-identity.
    pub svd_sweeps: usize,

    projection_seed: u64,

    // ── Training-phase state ──────────────────────────────────────────

    /// Shared term-document count builder. Owns vocab construction
    /// (encounter-order index assignment), TF counts, and DF counts.
    /// LSA reads both TF and DF from this builder for TF-IDF weighting.
    counts: TermDocumentCounts,

    // ── Post-finalize state ───────────────────────────────────────────

    /// IDF weights indexed by vocabulary position. Empty until finalize().
    idf_weights: Vec<f32>,

    /// Left singular vectors (U), numDocs × k. Empty until finalize().
    /// Retained (not just the derived `doc_vecs`) because the basis blob
    /// serializes the raw SVD factors U/σ/Vᵀ; keeping U makes the serialized
    /// blob byte-identical across ports.
    /// Document embeddings are still served from the pre-normalised `doc_vecs`.
    u: Vec<Vec<f32>>,

    /// Right singular vectors (Vᵀ), k × vocabSize. Empty until finalize().
    vt: Vec<Vec<f32>>,

    /// Singular values, length k. Empty until finalize().
    sigma: Vec<f32>,

    /// Left singular vectors scaled by sigma then L2-normalised:
    /// normalize(U[d] · diag(Σ)), numDocs × k. Document projections.
    doc_vecs: Vec<Vec<f32>>,

    /// Effective SVD rank after finalize().
    effective_rank: usize,

    /// Reduced-vocabulary cap K for the dense factorization.
    reduced_vocab_cap: usize,

    /// The frozen reduced vocabulary (term → reduced column) the basis was
    /// trained on. Projection + serialization key on THIS, not the
    /// full `counts.vocab`. Empty until `finalize()`.
    basis_vocab: HashMap<String, usize>,
}
