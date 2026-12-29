use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use moot_math_speedtest::DEFAULT_SEED;

use super::make::make;
use super::measurement::Measurement;
use super::rand_f32_01::rand_f32_01;
use super::time_loop::time_loop;

pub(crate) fn measure_float_simhash(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &dim in &[128usize, 384, 768, 1536] {
        let vector: Vec<f32> = (0..dim).map(|_| rand_f32_01(rng) * 2.0 - 1.0).collect();
        let t = time_loop(warmup, measure, || {
            black_box(substrate_ml::float_simhash::project(&vector, DEFAULT_SEED));
        });
        out.push(make("float_simhash_project", format!("dim={}", dim), t));
    }
    out
}
