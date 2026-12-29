// hybrid_recall/shingle_similarity.rs
//
// The `shingle_similarity` function.

use substrate_ml::shingle_similarity as substrate_shingle;

/// Deterministic Jaccard similarity over 3-character lowercase shingles.
///
/// Delegates to `substrate_ml::shingle_similarity::similarity` — the
/// substrate-owned kernel (I-25). Pinned by the shared conformance gate
/// (CRC 0x8a5d8888, 32-case cross-port vector). NeuronKit re-exports this
/// function so callers are unaffected.
pub fn shingle_similarity(a: &str, b: &str) -> f32 {
    substrate_shingle::similarity(a, b)
}
