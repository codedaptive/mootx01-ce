//! `similarity`: Jaccard similarity over the character-shingle sets of `a` and `b`.

use super::{shingles, similarity_sets};

/// Jaccard similarity over the character-shingle sets of `a` and `b`.
///
/// Returns `|S(a) ∩ S(b)| / |S(a) ∪ S(b)|` as an f32. Two empty inputs
/// score 0.0; otherwise the ratio of intersection to union cardinality.
pub fn similarity(a: &str, b: &str) -> f32 {
    similarity_sets(&shingles(a), &shingles(b))
}
