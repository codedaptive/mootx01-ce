use std::time::Instant;
use crate::ModelHost;
use super::{AfterLoad, BenchPlan, ModelBenchReport, run};

/// Pair scorer `model` over `pairs` of (query, passage), one pair per call.
pub fn pair(host: &ModelHost, model: &str, pairs: &[(String, String)], plan: BenchPlan, now: &dyn Fn() -> Instant,
            after_load: AfterLoad<'_>) -> ModelBenchReport {
    let call = |index: usize| host.score(model, &pairs[index].0, std::slice::from_ref(&pairs[index].1)).map(|_| ())
        .map_err(|e| e.to_string());
    run(model, "pair", pairs.len(), plan, host, now, after_load, &mut || call(0), &mut |index| call(index))
}
