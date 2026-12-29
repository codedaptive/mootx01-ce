//! `float_distance`: the float kernel and its three metric helpers.

use super::*;

// MARK: - Float distance functions

/// Compute the float distance between two float32 vectors: the kernel the
/// brute-force index scores every stored vector with. Public so a caller
/// that reads one stored vector and scores it here (the recall dense
/// back-fill) gets the value the nearest-neighbour search would have
/// reported for it.
///
/// Determinism boundary: reproducible within one build/config on one
/// platform. NOT four-way bit-identical (arch spec §6).
pub fn float_distance(probe: &[f32], candidate: &[f32], metric: FloatMetric) -> f32 {
    match metric {
        FloatMetric::Cosine => cosine_distance(probe, candidate),
        FloatMetric::L2     => l2_distance(probe, candidate),
        FloatMetric::Dot    => -dot_product(probe, candidate), // negate for "smaller = nearer"
    }
}

/// Cosine distance: 1 − cos(a, b).
///
/// Returns 1.0 when either vector is all-zero (safe fallback; undefined
/// cosine treated as maximum distance to avoid surfacing zero vectors
/// as spurious nearest neighbours).
fn cosine_distance(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0.0_f32;
    let mut norm_a = 0.0_f32;
    let mut norm_b = 0.0_f32;
    let n = a.len().min(b.len());
    for i in 0..n {
        dot   += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }
    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom == 0.0 {
        return 1.0;
    }
    // Clamp to [-1, 1] to guard against sqrt rounding.
    let cosine_sim = (dot / denom).clamp(-1.0, 1.0);
    1.0 - cosine_sim
}

/// L2 (Euclidean) distance: √Σ(aᵢ − bᵢ)².
fn l2_distance(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let sum: f32 = (0..n).map(|i| { let d = a[i] - b[i]; d * d }).sum();
    sum.sqrt()
}

/// Inner (dot) product: Σ(aᵢ × bᵢ). Caller negates for "smaller = nearer".
fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    (0..n).map(|i| a[i] * b[i]).sum()
}
