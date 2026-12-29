use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::lattice_distance::UDCTreeDistance;

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_lattice_distance(
    _rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    let pairs: &[(&str, &str)] = &[
        ("003", "004"),
        ("003.13", "003.14"),
        ("003.13.5.2", "003.13.5.7"),
        ("003.13.5.2.1.4.7.9", "003.13.5.2.1.4.7.8"),
    ];
    for (a, b) in pairs {
        let t = time_loop(warmup, measure, || {
            black_box(UDCTreeDistance::distance(a, b));
        });
        out.push(make("lattice_distance_udc", format!("len={}", a.len()), t));
    }
    out
}
