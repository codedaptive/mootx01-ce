//! `distance_from_bytes`: the three float metrics read straight from payload bytes.

/// Distance between `probe` and the stored vector `bytes` (little-endian
/// f32, `probe.len()` lanes) under `metric`, lower meaning closer for all
/// three metrics:
///
/// - cosine: `1 − cos(a, b)`, clamped, 1.0 when `‖a‖·‖b‖` is zero.
/// - l2: `√Σ(aᵢ−bᵢ)²`.
/// - dot: `−Σ aᵢbᵢ`, negated so the largest dot product ranks first.
///
/// The accumulation order is the sequential one the resident float index
/// uses (one f32 accumulator per sum, lanes in order), and the zero guard and
/// clamp are its own, so the same bits come out, NaN included. `bytes` must
/// hold at least `4 · probe.len()` bytes; trailing bytes are ignored.
pub fn distance_from_bytes(probe: &[f32], bytes: &[u8], metric: crate::engine::FloatMetric) -> f32 {
    let lanes = probe.iter().zip(bytes.chunks_exact(4));
    match metric {
        crate::engine::FloatMetric::Cosine => {
            let mut dot: f32 = 0.0;
            let mut norm_a: f32 = 0.0;
            let mut norm_b: f32 = 0.0;
            for (&p, c) in lanes {
                let v = f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                dot += p * v;
                norm_a += p * p;
                norm_b += v * v;
            }
            let denom = norm_a.sqrt() * norm_b.sqrt();
            // The resident index's guard exactly: only a zero `denom` takes
            // the 1.0 fallback. A NaN `denom` (an infinite norm times a zero
            // one) falls through to the quotient and comes out NaN, as it
            // does in the resident index.
            if denom == 0.0 { 1.0 } else { 1.0 - (dot / denom).clamp(-1.0, 1.0) }
        }
        crate::engine::FloatMetric::L2 => {
            // `Iterator::sum`, as the resident index does: the same
            // sequential fold with the same starting value, so even the
            // sign of a zero sum matches.
            let sum_sq: f32 = lanes
                .map(|(&p, c)| {
                    let d = p - f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                    d * d
                })
                .sum();
            sum_sq.sqrt()
        }
        crate::engine::FloatMetric::Dot => {
            let dot: f32 =
                lanes.map(|(&p, c)| p * f32::from_le_bytes([c[0], c[1], c[2], c[3]])).sum();
            -dot
        }
    }
}
