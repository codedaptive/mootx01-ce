use std::time::Duration;

use harness::SplitMix64;
use substrate_ml::bradley_terry::{BradleyTerryEstimator, PreferenceObservation};

use super::make::make;
use super::measurement::Measurement;
use super::time_loop::time_loop;

pub(crate) fn measure_bradley_terry(
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    use substrate_ml::bradley_terry::RowId;
    let mut out = Vec::new();
    for &n_items in &[10usize, 100, 1_000] {
        let ids: Vec<RowId> = (0..n_items).map(|_| RowId(rng.next() as u128)).collect();
        let obs: Vec<PreferenceObservation> = (0..n_items.min(50))
            .map(|i| {
                let winner = ids[i % n_items];
                let losers = vec![ids[(i + 1) % n_items], ids[(i + 2) % n_items]];
                PreferenceObservation::new(winner, losers)
            })
            .collect();
        let mut est = BradleyTerryEstimator::new(0.1, 0.001);
        let single = &obs[0];
        let t = time_loop(warmup, measure, || {
            est.observe(single);
        });
        out.push(make(
            "bradley_terry_observe",
            format!("items={}", n_items),
            t,
        ));
        let mut est2 = BradleyTerryEstimator::new(0.1, 0.001);
        let t = time_loop(warmup, measure, || {
            est2.observe_batch(&obs);
        });
        out.push(make(
            "bradley_terry_observe_batch",
            format!("items={},batch={}", n_items, obs.len()),
            t,
        ));
    }
    out
}
