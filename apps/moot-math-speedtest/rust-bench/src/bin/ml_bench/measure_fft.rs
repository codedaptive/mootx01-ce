use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_fft(_rng: &mut SplitMix64, warmup: Duration, measure: Duration) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n in &[64usize, 256, 1024, 4096, 16384] {
        let input: Vec<f64> = (0..n).map(|i| (i as f64 * 0.1).sin()).collect();
        let t = time_loop(warmup, measure, || {
            black_box(substrate_ml::fft::forward(&input));
        });
        out.push(make("fft_forward", format!("n={}", n), t));
        let t = time_loop(warmup, measure, || {
            black_box(substrate_ml::fft::magnitude_spectrum(&input));
        });
        out.push(make("fft_magnitude_spectrum", format!("n={}", n), t));
    }
    out
}
