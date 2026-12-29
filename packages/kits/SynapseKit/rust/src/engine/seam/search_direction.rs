//! `SearchDirection`: the ranking direction of a float-lane search.

/// Ranking direction for a float-lane search.
///
/// The float index ranks by cosine distance (`1 − cosineSimilarity`),
/// "nearer first" meaning smaller distance / larger similarity. Anti-
/// similarity retrieval ("find things UNLIKE this") wants the opposite end of
/// the SAME ranking: the
/// most DISSIMILAR vectors — bottom-K by cosine similarity, i.e. top-K by
/// cosine distance.
///
///   - `Nearest`  — most similar first (smallest cosine distance). The
///     default ordering.
///   - `Farthest` — most dissimilar first (largest cosine distance). NOT a
///     negated nearest-list (the farthest items are not in the nearest
///     top-K), so the index orders by the opposite end. No new distance
///     math — the same cosine, the opposite sort.
///
/// The exact indexes break ties by (vec_hash ASC, key ASC) in BOTH
/// directions (SPEC B-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SearchDirection {
    /// Most similar first (smallest cosine distance). Default behaviour.
    Nearest,
    /// Most dissimilar first (largest cosine distance). Anti-similarity.
    Farthest,
}
