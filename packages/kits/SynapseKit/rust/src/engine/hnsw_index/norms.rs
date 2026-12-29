//! The stored-norm helpers: the no-vector sentinel and `vector_norm`.

/// Sentinel stored in `HNSWIndex::norms` for a node with no usable vector: a
/// placeholder tombstone from `load_from_graph_rows`, or a persisted node whose
/// byte length disagrees with the graph's stride. Such a node's flat slot holds
/// zeros; the distance function returns the 1.0 fallback for it and `compact`
/// drops it. A real norm is a square root, never negative, so -1.0 cannot
/// collide with one.
pub(super) const NO_VECTOR_NORM: f32 = -1.0;

/// Euclidean norm of `v`: the f32 sum of squares in index order, then `sqrt`.
///
/// This is the ONE place a norm is computed. It runs once per node at node
/// creation (stored in `HNSWIndex::norms`) and once per probe per search or
/// insert, never inside a distance call. The fixed index-order summation is
/// what makes a stored norm equal a per-call recomputation bit for bit.
pub(super) fn vector_norm(v: &[f32]) -> f32 {
    let mut sq = 0.0_f32;
    for &x in v {
        sq += x * x;
    }
    sq.sqrt()
}
