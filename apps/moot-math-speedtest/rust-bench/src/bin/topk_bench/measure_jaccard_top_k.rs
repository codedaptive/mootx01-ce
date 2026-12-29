use std::time::Duration;

use harness::SplitMix64;
use substrate_kernel::kernel::KernelKind;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::jaccard;

use super::fingerprint_from_rng::fingerprint_from_rng;
use super::time_loop::time_loop;
use super::top_k_measurement::TopKMeasurement;

/// Brute-force Jaccard top-K — the production scan shape (SynapseKit
/// serves BinaryMetric::Jaccard from the brute-force engine; per-pair
/// math is substrate_types::jaccard). Descending insertion ladder,
/// same workload shape as the kernels' hamming_top_k; scalar only.
fn jaccard_top_k(
    probe: &Fingerprint256,
    candidates: &[Fingerprint256],
    k: usize,
) -> Vec<(usize, f64)> {
    if k == 0 {
        return Vec::new();
    }
    let mut best: Vec<(usize, f64)> = Vec::with_capacity(k);
    for (i, c) in candidates.iter().enumerate() {
        let s = jaccard::similarity(probe, c);
        if best.len() < k {
            let mut j = best.len();
            best.push((i, s));
            while j > 0 && best[j - 1].1 < s {
                best[j] = best[j - 1];
                j -= 1;
            }
            best[j] = (i, s);
        } else if s > best[k - 1].1 {
            let mut j = k - 1;
            while j > 0 && best[j - 1].1 < s {
                best[j] = best[j - 1];
                j -= 1;
            }
            best[j] = (i, s);
        }
    }
    best
}

pub(crate) fn measure_jaccard_top_k(
    rng: &mut SplitMix64,
    n: usize,
    k: usize,
    warmup: Duration,
    measure: Duration,
) -> TopKMeasurement {
    let probe = fingerprint_from_rng(rng);
    let candidates: Vec<Fingerprint256> = (0..n).map(|_| fingerprint_from_rng(rng)).collect();
    let mut sink: f64 = 0.0;

    let (iters, min, mean, stddev) = time_loop(warmup, measure, || {
        let result = jaccard_top_k(&probe, &candidates, k);
        if !result.is_empty() {
            sink += result[0].1;
        }
    });
    if sink == -1.0 {
        eprintln!("# sink: {}", sink);
    }

    TopKMeasurement {
        kernel: KernelKind::Scalar,
        n,
        k,
        iterations: iters,
        ns_min: min,
        ns_mean: mean,
        ns_stddev: stddev,
    }
}
