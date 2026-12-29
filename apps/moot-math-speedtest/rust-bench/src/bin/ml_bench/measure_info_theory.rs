use std::hint::black_box;
use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::info_theory::InformationTheory;

use super::make::make;
use super::measurement::Measurement;
use super::rand_f32_01::rand_f32_01;
use super::time_loop::time_loop;

pub(crate) fn measure_info_theory(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out = Vec::new();
    for &k in &[64usize, 256, 1024] {
        let make_dist = |rng: &mut SplitMix64| {
            let raw: Vec<f32> = (0..k).map(|_| rand_f32_01(rng)).collect();
            let s: f32 = raw.iter().sum();
            raw.iter().map(|x| x / s).collect::<Vec<_>>()
        };
        let p = make_dist(rng);
        let q = make_dist(rng);
        let t = time_loop(warmup, measure, || {
            black_box(InformationTheory::entropy(&p));
        });
        out.push(make("info_theory_entropy", format!("k={}", k), t));
        let t = time_loop(warmup, measure, || {
            black_box(InformationTheory::kl_divergence(&p, &q));
        });
        out.push(make("info_theory_kl", format!("k={}", k), t));
        let t = time_loop(warmup, measure, || {
            black_box(InformationTheory::cross_entropy(&p, &q));
        });
        out.push(make("info_theory_cross_entropy", format!("k={}", k), t));
        let side = (k as f64).sqrt() as usize;
        let mut joint: Vec<Vec<f32>> = (0..side)
            .map(|_| (0..side).map(|_| rand_f32_01(rng)).collect())
            .collect();
        let total: f32 = joint.iter().flatten().sum();
        for row in joint.iter_mut() {
            for v in row.iter_mut() {
                *v /= total;
            }
        }
        let t = time_loop(warmup, measure, || {
            black_box(InformationTheory::mutual_information(&joint));
        });
        out.push(make("info_theory_mi", format!("k={}", k), t));
    }
    out
}
