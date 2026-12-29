// codechi:test zit
//! Stored norms: the distance is bit-identical to a recomputed one.

use super::*;

// MARK: - Stored norm (distance bit-identity)

/// Reference formula: one pass that recomputes BOTH norms on every call.
/// This is the cosine distance the index computed before norms were
/// stored; the stored-norm path must reproduce its bits exactly.
fn recomputed_cosine_distance(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0.0_f32;
    let mut norm_a = 0.0_f32;
    let mut norm_b = 0.0_f32;
    for i in 0..a.len() {
        dot += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }
    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom == 0.0 {
        return 1.0;
    }
    1.0 - (dot / denom).clamp(-1.0, 1.0)
}

/// The stored-norm distance equals the per-call recomputation bit for bit,
/// over 384-dim vectors of widely varied magnitude (not unit length, so
/// the norms are not trivially 1), a zero vector, and a zero probe.
// slow: 301 sequential inserts at 384 dims, then 44 x 301 bit-pattern
// comparisons. Keep the full seeded magnitude and every-7th probe coverage;
// reducing the draw count changes both. 8.5-15 s alone
// (serial runs, 2026-11-05, debug build).
#[test]
fn stored_norm_distance_is_bit_identical_to_recomputed() {
    let mut rng: u64 = 0x5EED;
    let mut next = || -> f32 {
        rng = rng.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    };
    let dim = 384;
    let mut vecs: Vec<Vec<f32>> = (0..300)
        .map(|_| {
            // Magnitude 10^[-2, 2]: exercises norms far from 1.
            let scale = 10f32.powf(2.0 * next());
            (0..dim).map(|_| next() * scale).collect()
        })
        .collect();
    vecs.push(vec![0.0; dim]);

    let mut idx = make_index();
    for (i, v) in vecs.iter().enumerate() {
        idx.insert(format!("n{i}"), "m".into(), v.clone());
    }
    assert_eq!(idx.total_count(), vecs.len());

    let mut probes: Vec<Vec<f32>> = vecs.iter().step_by(7).cloned().collect();
    probes.push(vec![0.0; dim]);
    let mut compared = 0usize;
    for p in &probes {
        let p_norm = vector_norm(p);
        for (i, v) in vecs.iter().enumerate() {
            let stored = idx.cosine_distance_to_node(p, p_norm, i);
            let recomputed = recomputed_cosine_distance(p, v);
            assert_eq!(
                stored.to_bits(),
                recomputed.to_bits(),
                "node {i}: stored-norm {stored} vs recomputed {recomputed}"
            );
            compared += 1;
        }
    }
    assert_eq!(compared, probes.len() * vecs.len());
}
