use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use moot_math_speedtest::DEFAULT_SEED;
use substrate_ml::calibration::LLMCalibrationCurve;

use super::make::make;
use super::measurement::Measurement;
use super::rand_f32_01::rand_f32_01;
use super::time_loop::time_loop;

pub(crate) fn measure_llm_calibration(
    _rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &n_obs in &[100usize, 1_000, 10_000] {
        let mut curve = LLMCalibrationCurve::new();
        let mut local = SplitMix64::new(DEFAULT_SEED);
        for _ in 0..n_obs {
            let c = rand_f32_01(&mut local);
            let o = local.next() & 1 == 0;
            curve.observe(c, o);
        }
        let t = time_loop(warmup, measure, || {
            curve.observe(0.75, true);
        });
        out.push(make(
            "llm_calibration_observe",
            format!("warm_obs={}", n_obs),
            t,
        ));
        let t = time_loop(warmup, measure, || {
            black_box(curve.expected_calibration_error());
        });
        out.push(make(
            "llm_calibration_ece",
            format!("warm_obs={}", n_obs),
            t,
        ));
        let t = time_loop(warmup, measure, || {
            black_box(curve.brier_score());
        });
        out.push(make(
            "llm_calibration_brier",
            format!("warm_obs={}", n_obs),
            t,
        ));
    }
    out
}
