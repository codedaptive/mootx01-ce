use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use moot_math_speedtest::BENCH_ESTATE;
use substrate_ml::eigenvalue_centrality::EigenvalueCentrality;

use super::build_adjacency::build_adjacency;
use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_eigenvalue_centrality(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n in &[50usize, 200, 1_000] {
        let adjacency = build_adjacency(rng, n);
        // Telemetry is off because Intellectus is disabled by default; the
        // bench estate tag is only a label, so the bench times pure compute.
        let t = time_loop(warmup, measure, || {
            black_box(EigenvalueCentrality::compute(
                &adjacency, 100, 1e-6, BENCH_ESTATE, 0.0,
            ));
        });
        out.push(make("eigenvalue_centrality", format!("n={}", n), t));
    }
    out
}
