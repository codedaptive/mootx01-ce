// dot_query: the cosine between a unit float query and a stored int8 span.

/// Cosine between a unit float query `u` and a stored int8 span (sheet §4):
/// `Σ u_i × q_i × scale`, no renormalisation — the quantisation error is
/// accepted by ruling. f32 accumulation in index order, as the fixture
/// generator does, so identical rows give identical cosines.
pub fn dot_query(u: &[f32], q: &[i8], scale: f32) -> f32 {
    let mut acc: f32 = 0.0;
    for i in 0..u.len().min(q.len()) {
        acc += (u[i] * f32::from(q[i])) * scale;
    }
    acc
}
