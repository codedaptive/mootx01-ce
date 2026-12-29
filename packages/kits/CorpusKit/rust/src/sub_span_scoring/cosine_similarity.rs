// cosine_similarity.rs: `cosine_similarity`, cosine similarity (inline, no BLAS dependency).

/// L2-normalised cosine similarity between two equal-length f32 vectors.
///
/// Returns a value in [−1, 1]: 1.0 = identical direction, −1.0 = opposite,
/// 0.0 = orthogonal. Returns 0.0 when either vector is all-zero (no signal),
/// or when the lengths differ.
///
/// # Cross-port note
///
/// IEEE-754 f32 `+` and `*` are the same in Swift and Rust on the same
/// hardware. The result is reproducible-within-config, not universally
/// bit-identical across optimization levels.
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot: f32 = 0.0;
    let mut norm_a: f32 = 0.0;
    let mut norm_b: f32 = 0.0;
    for (&ai, &bi) in a.iter().zip(b.iter()) {
        dot += ai * bi;
        norm_a += ai * ai;
        norm_b += bi * bi;
    }
    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom <= 0.0 {
        0.0
    } else {
        dot / denom
    }
}
