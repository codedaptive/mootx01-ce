use std::time::Instant;
use crate::ModelHost;
use super::{AfterLoad, BenchPlan, ModelBenchReport, percentile};

/// `first` once (timed as the load), then `after_load`, then `item` for each
/// input index, `plan.repeats` times over `inputs`, and on over the inputs
/// until the items have run `plan.minimum_seconds`; every failure counted, the
/// first kept. No inputs is one failure.
#[allow(clippy::too_many_arguments)]
pub fn run(model: &str, kind: &str, inputs: usize, plan: BenchPlan, host: &ModelHost, now: &dyn Fn() -> Instant,
           after_load: AfterLoad<'_>, first: &mut dyn FnMut() -> Result<(), String>,
           item: &mut dyn FnMut(usize) -> Result<(), String>) -> ModelBenchReport {
    let repeats = plan.repeats;
    if inputs == 0 {
        return ModelBenchReport { model: model.into(), kind: kind.into(), inputs, repeats, load_seconds: None, items: 0,
            ms_per_item_median: None, ms_per_item_p95: None, failures: 1, first_failure: Some("no inputs".into()),
            load_state: host.load_states(), peak_resident_bytes: None, stack_sample: None, stress_process: None };
    }
    let (mut failures, mut first_failure) = (0, None);
    let mut failed = |error: String| { failures += 1; first_failure.get_or_insert(error); };
    let load_start = now();
    let load_seconds = match first() {
        Ok(()) => Some(now().duration_since(load_start).as_secs_f64()),
        Err(error) => { failed(error); None }
    };
    if load_seconds.is_some() { after_load(); }
    let planned = if load_seconds.is_some() { inputs.saturating_mul(repeats) } else { 0 };
    let mut timings = Vec::new();
    let items_start = now();
    let mut count = 0;
    while load_seconds.is_some()
        && (count < planned || now().duration_since(items_start).as_secs_f64() < plan.minimum_seconds) {
        let start = now();
        match item(count % inputs) {
            Ok(()) => timings.push(now().duration_since(start).as_nanos() as f64 / 1e6),
            Err(error) => failed(error),
        }
        count += 1;
    }
    ModelBenchReport { model: model.into(), kind: kind.into(), inputs, repeats, load_seconds, items: count,
        ms_per_item_median: percentile(&timings, 0.5), ms_per_item_p95: percentile(&timings, 0.95), failures,
        first_failure, load_state: host.load_states(), peak_resident_bytes: None, stack_sample: None, stress_process: None }
}
