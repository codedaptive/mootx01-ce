use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use moot_math_speedtest::{BENCH_ESTATE, DEFAULT_SEED};
use substrate_ml::nmf::NMFAlternatingLeastSquares;

use super::make::make;
use super::measurement::Measurement;
use super::rand_f32_01::rand_f32_01;
use super::time_loop::time_loop;

pub(crate) fn measure_nmf(_rng: &mut SplitMix64, warmup: Duration, measure: Duration) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &(m, n) in &[(16usize, 16usize), (32, 32), (64, 64), (128, 128)] {
        for &rank in &[4usize, 8, 16] {
            if rank >= m.min(n) {
                continue;
            }
            let mut rng = SplitMix64::new(DEFAULT_SEED ^ ((m * 1000 + n * 10 + rank) as u64));
            let v: Vec<Vec<f32>> = (0..m)
                .map(|_| (0..n).map(|_| rand_f32_01(&mut rng)).collect())
                .collect();
            // Telemetry is off because Intellectus is disabled by default; the
            // bench estate tag is only a label, so the bench times pure compute.
            let t = time_loop(warmup, measure, || {
                black_box(NMFAlternatingLeastSquares::factorize(
                    &v,
                    rank,
                    25,
                    1e-4,
                    DEFAULT_SEED,
                    BENCH_ESTATE,
                    0.0,
                ));
            });
            out.push(make(
                "nmf_factorize",
                format!("m={},n={},rank={}", m, n, rank),
                t,
            ));
        }
    }
    out
}
