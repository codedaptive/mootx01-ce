use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use moot_math_speedtest::BENCH_ESTATE;
use substrate_ml::anomaly::AnomalyDetection;

use super::make::make;
use super::measurement::Measurement;
use super::rand_f32_01::rand_f32_01;
use super::time_loop::time_loop;

pub(crate) fn measure_anomaly(rng: &mut SplitMix64, warmup: Duration, measure: Duration) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n in &[100usize, 1_000, 10_000, 100_000] {
        let window: Vec<f32> = (0..n).map(|_| rand_f32_01(rng)).collect();
        let current = rand_f32_01(rng);
        // Telemetry is off because Intellectus is disabled by default; the
        // bench estate tag is only a label, so the bench times pure compute.
        let t = time_loop(warmup, measure, || {
            black_box(AnomalyDetection::rolling_z_score(&window, current, BENCH_ESTATE, 0.0));
        });
        out.push(make("anomaly_z_score", format!("n={}", n), t));
        let t = time_loop(warmup, measure, || {
            black_box(AnomalyDetection::rolling_modified_z_score(
                &window, current, BENCH_ESTATE, 0.0,
            ));
        });
        out.push(make("anomaly_modified_z_score", format!("n={}", n), t));
    }
    out
}
