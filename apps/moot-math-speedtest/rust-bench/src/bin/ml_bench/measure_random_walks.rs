use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use moot_math_speedtest::DEFAULT_SEED;
use substrate_ml::random_walks::RandomWalks;

use super::build_adjacency::build_adjacency;
use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_random_walks(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n in &[100usize, 1_000, 10_000] {
        let adjacency = build_adjacency(rng, n);
        for &length in &[50usize, 200] {
            let t = time_loop(warmup, measure, || {
                black_box(RandomWalks::walk(&adjacency, 0, length, 0.15, DEFAULT_SEED));
            });
            out.push(make(
                "random_walks_walk",
                format!("n={},length={}", n, length),
                t,
            ));
        }
    }
    out
}
