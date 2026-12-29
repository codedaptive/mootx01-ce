// hybrid_recall/shingles.rs
//
// The `shingles` function.

use substrate_ml::shingle_similarity as substrate_shingle;

/// 3-character lowercase shingle set.
///
/// Delegates to `substrate_ml::shingle_similarity::shingles` — the
/// substrate-owned kernel (I-25). One implementation per substrate
/// atomic; NeuronKit re-exports this function for callers that already
/// import `neuron_kit` directly.
pub fn shingles(s: &str) -> std::collections::BTreeSet<String> {
    substrate_shingle::shingles(s)
}
