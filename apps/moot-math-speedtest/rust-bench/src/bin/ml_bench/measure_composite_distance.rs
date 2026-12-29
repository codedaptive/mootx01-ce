use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::composite_distance::CompositeDistance;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_composite_distance(
    _rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    let t = time_loop(warmup, measure, || {
        black_box(CompositeDistance::distance(0.42, 73, 0.6, 0.4, true));
    });
    out.push(make("composite_distance", "single_call".into(), t));
    out
}
