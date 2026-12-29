// codechi:test zit
//! `distance_from_bytes` against the vector formulas and the resident kernel.

use super::*;

#[test]
fn distance_from_bytes_matches_the_vector_formulas() {
    let probe = [1.0f32, 2.0, 3.0];
    let cand = [4.0f32, 5.0, 6.0];
    let bytes = bytes_of(&cand);
    assert_eq!(distance_from_bytes(&probe, &bytes, FloatMetric::Dot), -32.0);
    let l2 = distance_from_bytes(&probe, &bytes, FloatMetric::L2);
    assert_eq!(l2, (27.0f32).sqrt());
    let cos = distance_from_bytes(&probe, &bytes, FloatMetric::Cosine);
    let expect = 1.0 - (32.0f32 / (14.0f32.sqrt() * 77.0f32.sqrt())).clamp(-1.0, 1.0);
    assert_eq!(cos, expect);
    // A zero candidate has an undefined cosine: maximum-distance fallback.
    let zero = bytes_of(&[0.0, 0.0, 0.0]);
    assert_eq!(distance_from_bytes(&probe, &zero, FloatMetric::Cosine), 1.0);
}

#[test]
fn distance_from_bytes_is_bit_identical_to_the_resident_kernel() {
    use crate::engine::float_brute_force::float_distance;
    // Mixed signs, exact zeros and negative zeros (the cases where a
    // different summation seed would change a sign), over a width long
    // enough to expose any reordering of the accumulation.
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut next = move || {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    };
    let mut shapes: Vec<(Vec<f32>, Vec<f32>)> = Vec::new();
    for dim in [1usize, 3, 7, 64, 129] {
        let a: Vec<f32> = (0..dim).map(|_| next()).collect();
        let b: Vec<f32> = (0..dim).map(|_| next()).collect();
        shapes.push((a, b));
    }
    shapes.push((vec![0.0, -0.0, 0.0], vec![-1.0, 2.0, 3.0]));
    shapes.push((vec![0.0, 0.0], vec![0.0, 0.0]));
    shapes.push((vec![-0.0, -0.0], vec![1.0, 1.0]));
    shapes.push((vec![1.0, 0.0], vec![0.0, 1.0]));
    for (probe, candidate) in &shapes {
        let bytes = bytes_of(candidate);
        for metric in [FloatMetric::Cosine, FloatMetric::L2, FloatMetric::Dot] {
            let scanned = distance_from_bytes(probe, &bytes, metric);
            let resident = float_distance(probe, candidate, metric);
            assert_eq!(
                scanned.to_bits(),
                resident.to_bits(),
                "{metric:?} over {} lanes: scan {scanned} vs resident {resident}",
                probe.len()
            );
        }
    }
}

/// Components near 2e19 square past `f32::MAX` (3.4e38), so a norm is
/// infinite and `denom` can be NaN (infinity times a zero norm) or
/// infinite with an infinite dot (infinity over infinity). The scan takes
/// the resident kernel's branch for each of those, whatever that branch
/// returns, so the two stay one function of the inputs.
#[test]
fn distance_from_bytes_matches_the_resident_kernel_when_the_norm_overflows() {
    use crate::engine::float_brute_force::float_distance;
    let big = 2e19f32;
    let shapes: Vec<(Vec<f32>, Vec<f32>)> = vec![
        // An all-zero stored vector against an overflowing probe: infinity times zero.
        (vec![big, 0.0, 0.0], vec![0.0, 0.0, 0.0]),
        // The mirror: a zero probe against an overflowing stored vector.
        (vec![0.0, 0.0, 0.0], vec![big, 0.0, 0.0]),
        // Both norms infinite and the dot infinite: infinity over infinity.
        (vec![big, 0.0, 0.0], vec![big, 0.0, 0.0]),
        // An infinite denominator and a finite dot.
        (vec![big, big], vec![1.0, 1.0]),
        (vec![-big, big], vec![big, big]),
    ];
    for (probe, candidate) in &shapes {
        let bytes = bytes_of(candidate);
        for metric in [FloatMetric::Cosine, FloatMetric::L2, FloatMetric::Dot] {
            let scanned = distance_from_bytes(probe, &bytes, metric);
            let resident = float_distance(probe, candidate, metric);
            assert!(
                scanned.to_bits() == resident.to_bits()
                    || (scanned.is_nan() && resident.is_nan()),
                "{metric:?} over {probe:?} and {candidate:?}: scan {scanned} vs resident {resident}"
            );
        }
    }
}
